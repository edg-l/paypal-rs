mod common;

use paypal_rs::{ResponseError, orders::*, webhooks::ListWebhooks};
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CAPTURE: &str = "/v2/checkout/orders/O-1/capture";

async fn fail_once(server: &MockServer, verb: &str, url: &str, status: u16) {
    Mock::given(method(verb))
        .and(path(url))
        .respond_with(ResponseTemplate::new(status).set_body_json(json!({ "name": "INTERNAL_SERVER_ERROR" })))
        .up_to_n_times(1)
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn request_with_an_id_is_repeated() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    fail_once(&server, "POST", CAPTURE, 503).await;
    Mock::given(method("POST"))
        .and(path(CAPTURE))
        .and(header("PayPal-Request-Id", "capture-1"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": "O-1", "status": "COMPLETED" })))
        .expect(1)
        .mount(&server)
        .await;

    let order = client
        .execute(&CaptureOrder::new("O-1").request_id("capture-1"))
        .await?;
    assert_eq!(order.status, OrderStatus::Completed);
    Ok(())
}

#[tokio::test]
async fn request_without_an_id_is_not_repeated() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path(CAPTURE))
        .respond_with(ResponseTemplate::new(503).set_body_json(json!({ "name": "SERVICE_UNAVAILABLE" })))
        .expect(1)
        .mount(&server)
        .await;

    let result = client.execute(&CaptureOrder::new("O-1")).await;
    assert!(matches!(result, Err(ResponseError::ApiError(_))));
}

#[tokio::test]
async fn read_is_repeated_up_to_the_limit() {
    let (server, mut client) = common::start().await;
    client.max_retries = 1;
    Mock::given(method("GET"))
        .and(path("/v1/notifications/webhooks"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({ "name": "RATE_LIMIT_REACHED" })))
        .expect(2)
        .mount(&server)
        .await;

    let result = client.execute(&ListWebhooks::new()).await;
    assert!(matches!(result, Err(ResponseError::ApiError(e)) if e.name == "RATE_LIMIT_REACHED"));
}

#[tokio::test]
async fn long_wait_is_left_to_the_caller() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/notifications/webhooks"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "3600")
                .set_body_json(json!({ "name": "RATE_LIMIT_REACHED" })),
        )
        .expect(1)
        .mount(&server)
        .await;

    assert!(client.execute(&ListWebhooks::new()).await.is_err());
}

/// The first connection is closed without an answer, as in <https://github.com/edg-l/paypal-rs/issues/20>.
#[tokio::test]
async fn login_survives_a_dropped_connection() -> color_eyre::Result<()> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn read_login(stream: &mut tokio::net::TcpStream) {
        let mut request = Vec::new();
        while !request.ends_with(b"client_credentials") {
            assert_ne!(stream.read_buf(&mut request).await.unwrap(), 0);
        }
    }

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}", listener.local_addr()?);
    let server = tokio::spawn(async move {
        let (mut first, _) = listener.accept().await.unwrap();
        read_login(&mut first).await;
        drop(first);

        let (mut second, _) = listener.accept().await.unwrap();
        read_login(&mut second).await;
        let body = include_str!("resources/oauth_token.json");
        let answer = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n{body}", body.len());
        second.write_all(answer.as_bytes()).await.unwrap();
    });

    let client = paypal_rs::Client::new("id".to_string(), "secret".to_string(), paypal_rs::PaypalEnv::Mock(url));
    assert_eq!(client.get_access_token().await?.access_token, "TESTBEARERTOKEN");
    server.await?;
    Ok(())
}

#[tokio::test]
async fn declined_card_has_an_issue() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path(CAPTURE))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "name": "UNPROCESSABLE_ENTITY",
            "message": "The requested action could not be performed.",
            "debug_id": "abc",
            "details": [{
                "issue": "INSTRUMENT_DECLINED",
                "description": "The instrument was declined.",
                "links": [{ "href": "https://example.com", "rel": "help" }]
            }]
        })))
        .mount(&server)
        .await;

    let error = client.execute(&CaptureOrder::new("O-1")).await.unwrap_err();
    assert_eq!(error.issue(), Some("INSTRUMENT_DECLINED"));
    assert_eq!(
        error.to_string(),
        "UNPROCESSABLE_ENTITY: The requested action could not be performed.; \
         INSTRUMENT_DECLINED: The instrument was declined. (debug id abc)"
    );
}
