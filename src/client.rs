//! The paypal api wrapper client, which holds the http request client.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use reqwest::header::{self, HeaderMap};
use serde::{de::DeserializeOwned, Deserialize};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

use crate::{
    endpoint::Endpoint,
    errors::{PaypalError, ResponseError},
    HeaderParams, LIVE_ENDPOINT, SANDBOX_ENDPOINT,
};

/// Represents the access token returned by the OAuth2 authentication.
///
/// <https://developer.paypal.com/docs/api/get-an-access-token-postman/>
#[derive(Debug, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccessToken {
    /// The OAuth2 scopes.
    pub scope: String,
    /// The access token.
    pub access_token: String,
    /// The token type.
    pub token_type: String,
    /// The app id.
    pub app_id: String,
    /// Seconds until it expires.
    pub expires_in: u64,
    /// The nonce.
    pub nonce: String,
}

/// The time before its expiry at which a token is replaced, to not have it expire during a request.
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

/// An access token and the moment from which it is no longer used.
#[derive(Debug)]
struct CachedToken {
    token: AccessToken,
    renew_at: Instant,
}

/// Represents a client used to interact with the paypal api.
///
/// It logs in by itself on the first request, and again when the access token is about to expire.
///
/// Clones are cheap and share the access token, which lets one client serve a whole application.
#[derive(Debug, Clone)]
pub struct Client {
    /// The http client that makes the requests. Replace it to set a timeout or a proxy.
    pub http: reqwest::Client,
    /// Whether you are or not in a sandbox enviroment.
    pub env: PaypalEnv,
    client_id: String,
    secret: Secret,
    token: Arc<Mutex<Option<CachedToken>>>,
}

/// A client secret, which is left out of debug output.
#[derive(Clone)]
struct Secret(String);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[redacted]")
    }
}

/// The paypal api environment.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PaypalEnv {
    /// The live environment.
    Live,
    /// The sandbox environment.
    Sandbox,
    /// For mocking.
    Mock(String),
}

impl PaypalEnv {
    /// Returns the endpoint of this environment.
    pub fn endpoint(&self) -> &str {
        match &self {
            PaypalEnv::Live => LIVE_ENDPOINT,
            PaypalEnv::Sandbox => SANDBOX_ENDPOINT,
            PaypalEnv::Mock(endpoint) => endpoint.as_str(),
        }
    }

    /// Constructs a url from the target.
    pub fn make_url(&self, target: &str) -> String {
        assert!(target.starts_with('/'), "target path must start with '/'");
        format!("{}{}", self.endpoint(), target)
    }
}

impl Client {
    /// Returns a new client.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use paypal_rs::{Client, PaypalEnv};
    ///
    /// let clientid = std::env::var("PAYPAL_CLIENTID").unwrap();
    /// let secret = std::env::var("PAYPAL_SECRET").unwrap();
    ///
    /// let client = Client::new(clientid, secret, PaypalEnv::Sandbox);
    /// ```
    pub fn new(client_id: String, secret: String, env: PaypalEnv) -> Client {
        Client {
            http: reqwest::Client::new(),
            env,
            client_id,
            secret: Secret(secret),
            token: Arc::default(),
        }
    }

    /// Sets up the request headers as required on https://developer.paypal.com/docs/api/reference/api-requests/#http-request-headers
    async fn setup_headers(
        &self,
        builder: reqwest::RequestBuilder,
        header_params: HeaderParams,
    ) -> Result<reqwest::RequestBuilder, ResponseError> {
        let mut headers = HeaderMap::new();

        headers.append(header::ACCEPT, "application/json".parse().unwrap());

        let token = self.get_access_token().await?;
        headers.append(
            header::AUTHORIZATION,
            format!("Bearer {}", token.access_token).parse().unwrap(),
        );

        if let Some(merchant_payer_id) = header_params.merchant_payer_id {
            let assertion = auth_assertion(&self.client_id, &merchant_payer_id);
            headers.append("PayPal-Auth-Assertion", assertion.parse().unwrap());
        }

        if let Some(client_metadata_id) = header_params.client_metadata_id {
            headers.append("PayPal-Client-Metadata-Id", client_metadata_id.parse().unwrap());
        }

        if let Some(partner_attribution_id) = header_params.partner_attribution_id {
            headers.append("PayPal-Partner-Attribution-Id", partner_attribution_id.parse().unwrap());
        }

        if let Some(request_id) = header_params.request_id {
            headers.append("PayPal-Request-Id", request_id.parse().unwrap());
        }

        headers.append("Prefer", "return=representation".parse().unwrap());

        let content_type = header_params.content_type.as_deref().unwrap_or("application/json");
        headers.append(header::CONTENT_TYPE, content_type.parse().unwrap());

        Ok(builder.headers(headers))
    }

    /// Returns the current access token, and logs in first if there is none or it is about to expire.
    ///
    /// [Client::execute] calls this by itself. Use it to check the credentials early,
    /// or to make a request that this crate does not cover.
    pub async fn get_access_token(&self) -> Result<AccessToken, ResponseError> {
        // The lock is held during the login so that concurrent requests wait for it instead of each making their own.
        let mut cached = self.token.lock().await;
        if let Some(cached) = cached.as_ref().filter(|cached| Instant::now() < cached.renew_at) {
            return Ok(cached.token.clone());
        }

        let res = self
            .http
            .post(self.env.make_url("/v1/oauth2/token"))
            .basic_auth(&self.client_id, Some(&self.secret.0))
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header(header::ACCEPT, "application/json")
            .body("grant_type=client_credentials")
            .send()
            .await?;

        let token: AccessToken = decode(res).await?;
        *cached = Some(CachedToken {
            token: token.clone(),
            renew_at: Instant::now() + Duration::from_secs(token.expires_in).saturating_sub(EXPIRY_MARGIN),
        });
        Ok(token)
    }

    /// Executes the given endpoint with the given headers.
    pub async fn execute_ext<E>(&self, endpoint: &E, headers: HeaderParams) -> Result<E::Response, ResponseError>
    where
        E: Endpoint,
    {
        let mut url = self.env.make_url(&endpoint.relative_path());

        if let Some(query) = endpoint.query() {
            let query_string = serde_qs::to_string(&query).expect("serialize the query correctly");
            if !query_string.is_empty() {
                if !url.ends_with('?') {
                    url.push('?');
                }
                url.push_str(&query_string);
            }
        }

        let mut request = self.http.request(endpoint.method(), url);
        request = self.setup_headers(request, headers).await?;

        if let Some(body) = endpoint.body() {
            request = request.json(&body);
        }

        decode(request.send().await?).await
    }

    /// Executes the given endpoint with the default headers.
    pub async fn execute<E>(&self, endpoint: &E) -> Result<E::Response, ResponseError>
    where
        E: Endpoint,
    {
        self.execute_ext(endpoint, HeaderParams::default()).await
    }
}

/// Reads the response as `T`, or as a [PaypalError] if its status is not a success.
async fn decode<T: DeserializeOwned>(res: reqwest::Response) -> Result<T, ResponseError> {
    let status = res.status();
    let body = res.bytes().await?;

    if status.is_success() {
        // Endpoints that answer 204 No Content have a response type that deserializes from `null`.
        let json: &[u8] = if body.is_empty() { b"null" } else { &body };
        serde_json::from_slice(json).map_err(ResponseError::DecodeError)
    } else {
        match serde_json::from_slice::<PaypalError>(&body) {
            Ok(error) => Err(error.into()),
            Err(_) => Err(ResponseError::UnexpectedResponse {
                status,
                body: String::from_utf8_lossy(&body).into_owned(),
            }),
        }
    }
}

/// Returns the unsigned JWT with which a partner acts on behalf of a merchant.
///
/// <https://developer.paypal.com/api/rest/requests/#paypal-auth-assertion>
fn auth_assertion(client_id: &str, merchant_payer_id: &str) -> String {
    let claims = serde_json::json!({ "iss": client_id, "payer_id": merchant_payer_id });
    let encode = |part: &str| URL_SAFE_NO_PAD.encode(part);
    format!("{}.{}.", encode(r#"{"alg":"none"}"#), encode(&claims.to_string()))
}
