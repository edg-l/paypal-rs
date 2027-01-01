mod common;

use paypal_rs::{webhooks::*, HeaderParams, ResponseError};
use reqwest::header::HeaderMap;
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

// The odd spacing and the order of the keys have to reach PayPal unchanged.
const BODY: &str = r#"{"id":"WH-1",  "event_type":"PAYMENT.CAPTURE.COMPLETED","resource_type":"capture",
    "resource":{"status":"COMPLETED","id":"CAP1","amount":{"value":"5.00","currency_code":"USD"},
    "supplementary_data":{"related_ids":{"order_id":"ORDER1"}}}, "create_time":"2024-01-02T03:04:05.000Z"}"#;

fn headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert("PAYPAL-AUTH-ALGO", "SHA256withRSA".parse().unwrap());
    headers.insert("PAYPAL-CERT-URL", "https://api.paypal.com/cert".parse().unwrap());
    headers.insert("PAYPAL-TRANSMISSION-ID", "transmission".parse().unwrap());
    headers.insert("PAYPAL-TRANSMISSION-SIG", "signature".parse().unwrap());
    headers.insert("PAYPAL-TRANSMISSION-TIME", "2024-01-02T03:04:05Z".parse().unwrap());
    headers
}

async fn answer(server: &MockServer, status: &str) {
    Mock::given(method("POST"))
        .and(path("/v1/notifications/verify-webhook-signature"))
        .and(|request: &Request| {
            let sent = String::from_utf8_lossy(&request.body);
            sent.contains(BODY) && sent.contains(r#""webhook_id":"HOOK1""#)
        })
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "verification_status": status })))
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn verified_event_has_a_typed_resource() {
    let (server, client) = common::start().await;
    answer(&server, "SUCCESS").await;

    let event = client
        .verify_webhook("HOOK1", &headers(), BODY.as_bytes())
        .await
        .unwrap();
    let EventResource::Capture(capture) = event.typed_resource().unwrap() else {
        panic!("not a capture");
    };
    assert_eq!(capture.id, "CAP1");
    let related = capture.supplementary_data.unwrap().related_ids.unwrap();
    assert_eq!(related.order_id.as_deref(), Some("ORDER1"));
}

#[tokio::test]
async fn forged_event_is_refused() {
    let (server, client) = common::start().await;
    answer(&server, "FAILURE").await;

    let result = client.verify_webhook("HOOK1", &headers(), BODY.as_bytes()).await;
    assert!(matches!(result, Err(WebhookError::InvalidSignature)));
}

#[tokio::test]
async fn unknown_status_and_missing_header_are_refused() {
    let (server, client) = common::start().await;
    answer(&server, "SOMETHING_NEW").await;
    let result = client.verify_webhook("HOOK1", &headers(), BODY.as_bytes()).await;
    assert!(matches!(result, Err(WebhookError::InvalidSignature)));

    let mut unsigned = headers();
    unsigned.remove("paypal-transmission-sig");
    let result = client.verify_webhook("HOOK1", &unsigned, BODY.as_bytes()).await;
    assert!(matches!(
        result,
        Err(WebhookError::MissingHeader("paypal-transmission-sig"))
    ));
}

#[test]
fn resources_follow_the_kind_of_event() {
    let kind = |event_type: &str, resource: serde_json::Value| {
        let event: WebhookEvent =
            serde_json::from_value(json!({ "id": "WH-1", "event_type": event_type, "resource": resource })).unwrap();
        event.typed_resource().unwrap()
    };

    let subscription = json!({ "id": "I-1", "status": "ACTIVE" });
    assert!(matches!(
        kind("BILLING.SUBSCRIPTION.ACTIVATED", subscription),
        EventResource::Subscription(_)
    ));
    let order = json!({ "id": "O-1", "status": "APPROVED" });
    assert!(matches!(
        kind("CHECKOUT.ORDER.APPROVED", order),
        EventResource::Order(_)
    ));
    assert!(matches!(
        kind("VAULT.PAYMENT-TOKEN.DELETED", json!({ "id": "T-1" })),
        EventResource::PaymentToken(_)
    ));
    assert!(matches!(
        kind("PAYMENT.SALE.COMPLETED", json!({ "id": "S-1" })),
        EventResource::Other(_)
    ));
}

#[tokio::test]
async fn create_webhook() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/notifications/webhooks"))
        .and(body_json(
            json!({ "url": "https://example.com/paypal", "event_types": [{ "name": "PAYMENT.CAPTURE.COMPLETED" }] }),
        ))
        .respond_with(
            ResponseTemplate::new(201).set_body_json(json!({ "id": "HOOK1", "url": "https://example.com/paypal" })),
        )
        .mount(&server)
        .await;

    let payload = WebhookPayload::new("https://example.com/paypal", ["PAYMENT.CAPTURE.COMPLETED"]);
    let webhook = client.execute(&CreateWebhook::new(payload)).await.unwrap();
    assert_eq!(webhook.id, "HOOK1");
}

#[tokio::test]
async fn invalid_header_is_an_error() {
    let (_server, client) = common::start().await;
    let headers = HeaderParams {
        client_metadata_id: Some("line\nbreak".to_string()),
        ..Default::default()
    };
    let result = client.execute_ext(&ListWebhooks::new(), headers).await;
    assert!(matches!(result, Err(ResponseError::InvalidHeader(_))));
}

/// The event is one that the sandbox sent after a refund.
#[test]
fn genuine_refund_event() {
    let event: WebhookEvent = serde_json::from_str(include_str!("resources/refund_event.json")).unwrap();
    let EventResource::Refund(refund) = event.typed_resource().unwrap() else {
        panic!("not a refund");
    };
    assert_eq!(refund.amount, Some(Money::eur("2.00")));
}
