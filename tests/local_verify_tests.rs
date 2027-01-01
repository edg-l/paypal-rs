#![cfg(feature = "local-verify")]

use paypal_rs::{Client, PaypalEnv, webhooks::*};
use reqwest::header::HeaderMap;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const BODY: &[u8] = include_bytes!("resources/webhook_signed.json");
const SIGNATURE: &str = include_str!("resources/webhook_signed.sig");
const CERTIFICATE: &str = include_str!("resources/webhook_cert.pem");
const CERTIFICATE_PATH: &str = "/v1/notifications/certs/CERT-1";

async fn start(certificate: &str, downloads: u64) -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(CERTIFICATE_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_string(certificate))
        .expect(downloads)
        .mount(&server)
        .await;
    let client = Client::new("id".to_string(), "secret".to_string(), PaypalEnv::Mock(server.uri()));
    (server, client)
}

fn headers(certificate_url: &str, signature: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("paypal-auth-algo", "SHA256withRSA".parse().unwrap());
    headers.insert("paypal-cert-url", certificate_url.parse().unwrap());
    headers.insert("paypal-transmission-id", "transmission".parse().unwrap());
    headers.insert("paypal-transmission-sig", signature.parse().unwrap());
    headers.insert("paypal-transmission-time", "2024-01-02T03:04:05Z".parse().unwrap());
    headers
}

#[tokio::test]
async fn genuine_events_need_one_download() {
    let (server, client) = start(CERTIFICATE, 1).await;
    let headers = headers(&format!("{}{CERTIFICATE_PATH}", server.uri()), SIGNATURE);
    for _ in 0..2 {
        let event = client.verify_webhook_locally("HOOK1", &headers, BODY).await.unwrap();
        assert!(matches!(event.typed_resource().unwrap(), EventResource::Capture(_)));
    }
}

#[tokio::test]
async fn changed_events_are_refused() {
    let (server, client) = start(CERTIFICATE, 1).await;
    let url = format!("{}{CERTIFICATE_PATH}", server.uri());
    let good = headers(&url, SIGNATURE);

    let other_body = String::from_utf8_lossy(BODY).replace("CAP1", "CAP2");
    let result = client
        .verify_webhook_locally("HOOK1", &good, other_body.as_bytes())
        .await;
    assert!(matches!(result, Err(WebhookError::InvalidSignature)));

    let result = client.verify_webhook_locally("HOOK2", &good, BODY).await;
    assert!(matches!(result, Err(WebhookError::InvalidSignature)));

    let mut later = good.clone();
    later.insert("paypal-transmission-time", "2025-01-02T03:04:05Z".parse().unwrap());
    let result = client.verify_webhook_locally("HOOK1", &later, BODY).await;
    assert!(matches!(result, Err(WebhookError::InvalidSignature)));

    for signature in ["", "Zm9yZ2Vk", "not base64"] {
        let result = client
            .verify_webhook_locally("HOOK1", &headers(&url, signature), BODY)
            .await;
        assert!(matches!(result, Err(WebhookError::InvalidSignature)));
    }
}

#[tokio::test]
async fn expired_certificate_is_refused() {
    let (server, client) = start(include_str!("resources/webhook_cert_expired.pem"), 1).await;
    let signature = include_str!("resources/webhook_signed_expired.sig");
    let headers = headers(&format!("{}{CERTIFICATE_PATH}", server.uri()), signature);
    let result = client.verify_webhook_locally("HOOK1", &headers, BODY).await;
    assert!(matches!(result, Err(WebhookError::InvalidSignature)));
}

/// Someone who signs an event with a key of their own has to host the certificate for it somewhere.
#[tokio::test]
async fn certificate_of_another_host_is_not_downloaded() {
    let (server, mut client) = start(CERTIFICATE, 0).await;
    client.env = PaypalEnv::Live;
    let own = format!("{}{CERTIFICATE_PATH}", server.uri());
    for url in [
        own.as_str(),
        "https://api.paypal.com.example.com/v1/notifications/certs/CERT-1",
        "https://api.paypal.com@example.com/v1/notifications/certs/CERT-1",
        "https://user@api.paypal.com/v1/notifications/certs/CERT-1",
        "http://api.paypal.com/v1/notifications/certs/CERT-1",
        "https://api.paypal.com/v1/notifications/certs/../../other",
        "https://api.sandbox.paypal.com/v1/notifications/certs/CERT-1",
        "nonsense",
    ] {
        let result = client
            .verify_webhook_locally("HOOK1", &headers(url, SIGNATURE), BODY)
            .await;
        assert!(
            matches!(result, Err(WebhookError::InvalidSignature)),
            "{url}: {result:?}"
        );
    }
}
