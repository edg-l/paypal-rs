mod common;

use paypal_rs::{disputes::*, invoices::*, reports::TransactionSearch, webhooks::EventQuery};
use serde_json::json;
use wiremock::matchers::{body_json, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn pages_of_disputes_are_linked_by_a_token() {
    let (server, client) = common::start().await;
    let next = format!(
        "{}/v1/customer/disputes?page_size=1&next_page_token=a%2Bb%3D",
        server.uri()
    );
    Mock::given(method("GET"))
        .and(path("/v1/customer/disputes"))
        .and(query_param_is_missing("next_page_token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({ "items": [{ "dispute_id": "PP-D-1" }], "links": [{ "href": next, "rel": "next" }] }),
        ))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/customer/disputes"))
        .and(query_param("next_page_token", "a+b="))
        .and(query_param("page_size", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "items": [{ "dispute_id": "PP-D-2" }] })))
        .expect(1)
        .mount(&server)
        .await;

    let list = ListDisputes::new().query(DisputeQuery::new().page_size(1));
    let disputes = client.fetch_all(&list).await.unwrap();
    let ids: Vec<_> = disputes.iter().map(|dispute| dispute.dispute_id.as_str()).collect();
    assert_eq!(ids, ["PP-D-1", "PP-D-2"]);
}

#[tokio::test]
async fn provide_evidence() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/customer/disputes/PP-D-1/provide-evidence"))
        .and(body_json(json!({ "evidences": [
            {
                "evidence_type": "PROOF_OF_FULFILLMENT",
                "evidence_info": { "tracking_info": [{ "carrier_name": "DHL", "tracking_number": "42" }] }
            },
            { "evidence_type": "PROOF_OF_REFUND", "evidence_info": { "refund_ids": ["REF1"] } }
        ] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "links": [] })))
        .expect(1)
        .mount(&server)
        .await;

    let evidence = [Evidence::shipped("DHL", "42"), Evidence::refunded("REF1")];
    client.execute(&ProvideEvidence::new("PP-D-1", evidence)).await.unwrap();
}

/// PayPal refuses nanoseconds everywhere. Disputes need milliseconds, and webhook events refuse them.
#[test]
fn dates_are_written_as_each_api_reads_them() {
    let date: chrono::DateTime<chrono::Utc> = "2024-01-02T03:04:05.123456789Z".parse().unwrap();
    let query = serde_json::to_value(DisputeQuery::new().start_time(date)).unwrap();
    assert_eq!(query, json!({ "start_time": "2024-01-02T03:04:05.123Z" }));
    let query = serde_json::to_value(EventQuery::new().start_time(date)).unwrap();
    assert_eq!(query, json!({ "start_time": "2024-01-02T03:04:05Z" }));
    let query = serde_json::to_value(TransactionSearch::new(date, date)).unwrap();
    assert_eq!(
        query,
        json!({ "start_date": "2024-01-02T03:04:05Z", "end_date": "2024-01-02T03:04:05Z" })
    );
}

#[tokio::test]
async fn qr_code_is_read_from_a_form() {
    let (server, client) = common::start().await;
    let form = "--b1\r\nContent-Disposition: form-data; name=\"image\"\r\nContent-Type: text/plain\r\n\r\n\
                iVBORw0KGgo=\r\n--b1--";
    Mock::given(method("POST"))
        .and(path("/v2/invoicing/invoices/INV2-1/generate-qr-code"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(form, "multipart/form-data; boundary=b1"))
        .mount(&server)
        .await;

    let code = client.execute(&GenerateInvoiceQrCode::new("INV2-1")).await.unwrap();
    assert_eq!(code.png, b"\x89PNG\r\n\x1a\n");
}
