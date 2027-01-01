use paypal_rs::{Client, PaypalEnv};
use wiremock::matchers::{basic_auth, body_string, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn create_client(url: &str) -> Client {
    Client::new(
        "clientid".to_string(),
        "secret".to_string(),
        PaypalEnv::Mock(url.to_string()),
    )
}

#[tokio::test]
async fn test_auth() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let mock_server = MockServer::start().await;

    let access_token: serde_json::Value = serde_json::from_str(include_str!("resources/oauth_token.json")).unwrap();

    Mock::given(method("POST"))
        .and(path("/v1/oauth2/token"))
        .and(basic_auth("clientid", "secret"))
        .and(header("Content-Type", "application/x-www-form-urlencoded"))
        .and(body_string("grant_type=client_credentials"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&access_token))
        .expect(1)
        .mount(&mock_server)
        .await;

    let client = create_client(&mock_server.uri());

    let clone = client.clone();
    let (first, second) = tokio::join!(client.get_access_token(), clone.get_access_token());
    assert_eq!(first?.access_token, "TESTBEARERTOKEN");
    assert_eq!(second?.access_token, "TESTBEARERTOKEN");

    Ok(())
}

#[tokio::test]
async fn rejected_login_is_an_api_error() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/oauth2/token"))
        .respond_with(ResponseTemplate::new(401).set_body_json(serde_json::json!({
            "error": "invalid_client",
            "error_description": "Client Authentication failed"
        })))
        .mount(&mock_server)
        .await;

    let result = create_client(&mock_server.uri()).get_access_token().await;
    assert!(
        matches!(result, Err(paypal_rs::errors::ResponseError::ApiError(e)) if e.error.as_deref() == Some("invalid_client"))
    );
}
