//! The paypal api wrapper client, which holds the http request client.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::{
    Method, StatusCode,
    header::{self, HeaderMap, HeaderValue},
};
use serde::Deserialize;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

use crate::{
    HeaderParams, LIVE_ENDPOINT, SANDBOX_ENDPOINT,
    endpoint::{Endpoint, PagedEndpoint},
    errors::{PaypalError, ResponseError},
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

/// The time before a request is repeated for the first time. It doubles each time after that.
const FIRST_WAIT: Duration = Duration::from_millis(500);

/// The longest time that PayPal can ask to wait. The error is returned if it asks for more.
const LONGEST_WAIT: Duration = Duration::from_secs(30);

/// An access token and the moment from which it is no longer used.
#[derive(Debug)]
struct CachedToken {
    token: Secret<AccessToken>,
    renew_at: Instant,
}

/// The last certificate that signed a webhook event.
#[cfg(feature = "local-verify")]
#[derive(Debug)]
struct CachedCertificate {
    url: String,
    pem: Vec<u8>,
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
    /// How often to repeat a request after a network or server error. The default is 2.
    ///
    /// Applies only to requests that are safe to repeat: those that read, and those with a `request_id`.
    pub max_retries: u32,
    client_id: String,
    secret: Secret<String>,
    token: Arc<Mutex<Option<CachedToken>>>,
    #[cfg(feature = "local-verify")]
    certificate: Arc<Mutex<Option<CachedCertificate>>>,
}

/// A value that is left out of debug output.
#[derive(Clone)]
struct Secret<T>(T);

impl<T> std::fmt::Debug for Secret<T> {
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
            max_retries: 2,
            client_id,
            secret: Secret(secret),
            token: Arc::default(),
            #[cfg(feature = "local-verify")]
            certificate: Arc::default(),
        }
    }

    /// Sets up the request headers as required on https://developer.paypal.com/docs/api/reference/api-requests/#http-request-headers
    async fn setup_headers(
        &self,
        builder: reqwest::RequestBuilder,
        header_params: HeaderParams,
    ) -> Result<reqwest::RequestBuilder, ResponseError> {
        let mut headers = HeaderMap::new();

        // The QR code of an invoice is a form. PayPal refuses the request if only json is accepted.
        headers.append(header::ACCEPT, "application/json, multipart/form-data".parse()?);

        let token = self.get_access_token().await?;
        headers.append(header::AUTHORIZATION, format!("Bearer {}", token.access_token).parse()?);

        if let Some(merchant_payer_id) = header_params.merchant_payer_id {
            let assertion = auth_assertion(&self.client_id, &merchant_payer_id);
            headers.append("PayPal-Auth-Assertion", assertion.parse()?);
        }

        if let Some(client_metadata_id) = header_params.client_metadata_id {
            headers.append("PayPal-Client-Metadata-Id", client_metadata_id.parse()?);
        }

        if let Some(partner_attribution_id) = header_params.partner_attribution_id {
            headers.append("PayPal-Partner-Attribution-Id", partner_attribution_id.parse()?);
        }

        headers.append("Prefer", "return=representation".parse()?);

        let content_type = header_params.content_type.as_deref().unwrap_or("application/json");
        headers.append(header::CONTENT_TYPE, content_type.parse()?);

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
            return Ok(cached.token.0.clone());
        }

        let request = self
            .http
            .post(self.env.make_url("/v1/oauth2/token"))
            .basic_auth(&self.client_id, Some(&self.secret.0))
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header(header::ACCEPT, "application/json")
            .body("grant_type=client_credentials");

        let body = self.send(request, true).await?;
        let token: AccessToken = serde_json::from_slice(&body).map_err(ResponseError::DecodeError)?;
        *cached = Some(CachedToken {
            token: Secret(token.clone()),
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

        let method = endpoint.method();
        let mut repeatable = method == Method::GET;
        let mut request = self.http.request(method, url);
        request = self.setup_headers(request, headers).await?;

        if let Some(key) = endpoint.idempotency_key() {
            request = request.header("PayPal-Request-Id", HeaderValue::from_str(key)?);
            repeatable = true;
        }

        if let Some(body) = endpoint.body() {
            request = request.json(&body);
        }

        let body = self.send(request, repeatable).await?;
        E::read(&body).map_err(ResponseError::DecodeError)
    }

    /// Returns the body of the response, and repeats the request after a network or server error if that is safe.
    async fn send(&self, request: reqwest::RequestBuilder, repeatable: bool) -> Result<Vec<u8>, ResponseError> {
        let mut retries = if repeatable { self.max_retries } else { 0 };
        let mut wait = FIRST_WAIT;
        loop {
            let Some(attempt) = request.try_clone().filter(|_| retries > 0) else {
                return read_body(request.send().await?).await;
            };
            match attempt.send().await {
                Ok(res) if res.status() == StatusCode::TOO_MANY_REQUESTS || res.status().is_server_error() => {
                    let asked = res.headers().get(header::RETRY_AFTER);
                    let asked = asked.and_then(|value| value.to_str().ok()?.parse().ok());
                    let asked = asked.map_or(wait, Duration::from_secs);
                    if asked > LONGEST_WAIT {
                        return read_body(res).await;
                    }
                    wait = wait.max(asked);
                }
                Ok(res) => match read_body(res).await {
                    // The connection broke while the body was on its way.
                    Err(ResponseError::HttpError(_)) => {}
                    result => return result,
                },
                Err(error) if error.is_builder() => return Err(error.into()),
                Err(_) => {}
            }
            tokio::time::sleep(wait).await;
            wait *= 2;
            retries -= 1;
        }
    }

    /// Returns the certificate that signed a webhook event, or `None` if it is not from PayPal.
    #[cfg(feature = "local-verify")]
    pub(crate) async fn signing_certificate(&self, url: &str) -> Result<Option<Vec<u8>>, ResponseError> {
        // The address comes with the request, and anyone can host a certificate of their own.
        let hosts = match &self.env {
            PaypalEnv::Live => ["https://api.paypal.com", "https://api-m.paypal.com"],
            PaypalEnv::Sandbox => ["https://api.sandbox.paypal.com", "https://api-m.sandbox.paypal.com"],
            PaypalEnv::Mock(endpoint) => [endpoint.as_str(); 2],
        };
        let is_from_paypal = reqwest::Url::parse(url).is_ok_and(|parsed| {
            parsed.as_str() == url
                && parsed.path().starts_with("/v1/notifications/certs/")
                && parsed.username().is_empty()
                && hosts.iter().any(|host| parsed.origin().ascii_serialization() == *host)
        });
        if !is_from_paypal {
            return Ok(None);
        }

        let mut cached = self.certificate.lock().await;
        if let Some(cached) = cached.as_ref().filter(|cached| cached.url == url) {
            return Ok(Some(cached.pem.clone()));
        }
        let pem = self.send(self.http.get(url), true).await?;
        *cached = Some(CachedCertificate {
            url: url.to_string(),
            pem: pem.clone(),
        });
        Ok(Some(pem))
    }

    /// Executes the given endpoint for every page, and returns the items of all.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn example(client: paypal_rs::Client) -> Result<(), paypal_rs::ResponseError> {
    /// use paypal_rs::subscriptions::*;
    ///
    /// let plans = client.fetch_all(&ListPlans::new()).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn fetch_all<E>(&self, endpoint: &E) -> Result<Vec<E::Item>, ResponseError>
    where
        E: PagedEndpoint,
    {
        let mut next = Some(endpoint.clone().first_page());
        let mut all = Vec::new();
        while let Some(endpoint) = next {
            let response = self.execute(&endpoint).await?;
            let (items, following) = endpoint.next_page(response);
            all.extend(items);
            next = following;
        }
        Ok(all)
    }

    /// Executes the given endpoint with the default headers.
    pub async fn execute<E>(&self, endpoint: &E) -> Result<E::Response, ResponseError>
    where
        E: Endpoint,
    {
        self.execute_ext(endpoint, HeaderParams::default()).await
    }
}

/// Returns the body, or the [PaypalError] in it if the status is not a success.
async fn read_body(res: reqwest::Response) -> Result<Vec<u8>, ResponseError> {
    let status = res.status();
    let body = res.bytes().await?;

    if status.is_success() {
        return Ok(body.into());
    }
    match serde_json::from_slice::<PaypalError>(&body) {
        Ok(error) => Err(error.into()),
        Err(_) => Err(ResponseError::UnexpectedResponse {
            status,
            body: String::from_utf8_lossy(&body).into_owned(),
        }),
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
