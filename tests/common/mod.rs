use paypal_rs::{Client, PaypalEnv};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Starts a server that accepts logins, and returns it with a client for it.
pub async fn start() -> (MockServer, Client) {
    let server = MockServer::start().await;
    let token: serde_json::Value = serde_json::from_str(include_str!("../resources/oauth_token.json")).unwrap();
    Mock::given(method("POST"))
        .and(path("/v1/oauth2/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(token))
        .mount(&server)
        .await;
    let client = Client::new(
        "clientid".to_string(),
        "secret".to_string(),
        PaypalEnv::Mock(server.uri()),
    );
    (server, client)
}
