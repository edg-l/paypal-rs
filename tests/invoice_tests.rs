mod common;

use paypal_rs::{HeaderParams, ResponseError, invoices::*};
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

fn paid_invoice() -> serde_json::Value {
    json!({
        "id": "INV2-TEST",
        "status": "PAID",
        "detail": {
            "currency_code": "EUR",
            "invoice_date": "2023-05-14",
            "metadata": {
                "create_time": "2023-05-14T10:00:00Z",
                "last_updated_by": "merchant@example.com",
                "cancelled_by": "merchant@example.com"
            }
        },
        "items": [{
            "name": "Mug",
            "quantity": "1",
            "unit_amount": { "currency_code": "EUR", "value": "10.00" },
            "item_date": "2023-05-13"
        }],
        "amount": { "currency_code": "EUR", "value": "10.00" },
        "payments": {
            "paid_amount": { "currency_code": "EUR", "value": "10.00" },
            "transactions": [{ "payment_id": "PAY1", "payment_date": "2023-05-15", "method": "PAYPAL" }]
        },
        "refunds": {
            "transactions": [{ "refund_id": "REF1", "refund_date": "2023-05-16", "method": "PAYPAL" }]
        }
    })
}

#[tokio::test]
async fn get_paid_invoice() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/invoicing/invoices/INV2-TEST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(paid_invoice()))
        .mount(&server)
        .await;

    let invoice: Invoice = client.execute(&GetInvoice::new("INV2-TEST")).await?;

    let metadata = invoice.detail.metadata.unwrap();
    assert_eq!(metadata.last_updated_by.as_deref(), Some("merchant@example.com"));
    assert_eq!(metadata.cancelled_by.as_deref(), Some("merchant@example.com"));
    let payment = &invoice.payments.unwrap().transactions.unwrap()[0];
    assert_eq!(payment.payment_date.unwrap().to_string(), "2023-05-15");
    let refund = &invoice.refunds.unwrap().transactions.unwrap()[0];
    assert_eq!(refund.refund_date.unwrap().to_string(), "2023-05-16");
    assert_eq!(invoice.items.unwrap()[0].item_date.unwrap().to_string(), "2023-05-13");
    Ok(())
}

#[tokio::test]
async fn delete_accepts_no_content() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    client.execute(&DeleteInvoice::new("INV2-TEST")).await?;
    Ok(())
}

#[tokio::test]
async fn send_returns_link() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v2/invoicing/invoices/INV2-TEST/send"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "href": "https://www.paypal.com/invoice/p/#TEST",
            "rel": "payer-view",
            "method": "GET"
        })))
        .mount(&server)
        .await;

    let link = client.execute(&SendInvoice::new("INV2-TEST")).await?;
    assert_eq!(link.rel.as_deref(), Some("payer-view"));
    Ok(())
}

#[tokio::test]
async fn list_sends_query_and_auth_assertion() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/invoicing/invoices"))
        .and(query_param("page", "2"))
        .and(header(
            "PayPal-Auth-Assertion",
            // {"alg":"none"}.{"iss":"clientid","payer_id":"MERCHANT"}.
            "eyJhbGciOiJub25lIn0.eyJpc3MiOiJjbGllbnRpZCIsInBheWVyX2lkIjoiTUVSQ0hBTlQifQ.",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "total_items": 0, "total_pages": 0, "items": [], "links": []
        })))
        .mount(&server)
        .await;

    let list = ListInvoices::new().query(PageQuery::new().page(2));
    let headers = HeaderParams {
        merchant_payer_id: Some("MERCHANT".to_string()),
        ..Default::default()
    };
    client.execute_ext(&list, headers).await?;
    Ok(())
}

#[tokio::test]
async fn error_without_details() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "name": "INTERNAL_SERVER_ERROR",
            "message": "An internal server error occurred.",
            "debug_id": "90957fca61718"
        })))
        .mount(&server)
        .await;

    let result = client.execute(&GetInvoice::new("INV2-TEST")).await;
    assert!(matches!(result, Err(ResponseError::ApiError(e)) if e.name == "INTERNAL_SERVER_ERROR"));
}

#[tokio::test]
async fn record_payment() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v2/invoicing/invoices/INV2-TEST/payments"))
        .and(body_json(json!({
            "payment_date": "2023-05-15",
            "method": "CASH",
            "amount": { "currency_code": "EUR", "value": "10.00" }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "payment_id": "EXTR-1" })))
        .mount(&server)
        .await;

    let payment = PaymentDetail::new(PaymentMethod::Cash)
        .payment_date(chrono::NaiveDate::from_ymd_opt(2023, 5, 15).unwrap())
        .amount(Money::eur("10.00"));
    let reference = client.execute(&RecordInvoicePayment::new("INV2-TEST", payment)).await?;
    assert_eq!(reference.payment_id, "EXTR-1");
    Ok(())
}

#[tokio::test]
async fn gateway_page_is_kept_in_the_error() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<h1>Bad Gateway</h1>"))
        .mount(&server)
        .await;

    let result = client.execute(&GetInvoice::new("INV2-TEST")).await;
    assert!(matches!(result, Err(ResponseError::UnexpectedResponse { status, body })
        if status == 502 && body.contains("Bad Gateway")));
}

/// PayPal documents this call as one without a response body, and sends one.
#[tokio::test]
async fn cancel_accepts_an_undocumented_body() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v2/invoicing/invoices/INV2-TEST/cancel"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "INV2-TEST" })))
        .mount(&server)
        .await;

    client.execute(&CancelInvoice::new("INV2-TEST")).await?;
    Ok(())
}
