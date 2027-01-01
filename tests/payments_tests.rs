mod common;

use paypal_rs::api::payments::*;
use paypal_rs::data::common::Money;
use paypal_rs::data::invoice::PaymentTermType;
use paypal_rs::data::orders::{CardBrand, Order, OrderStatus, TaxIdType};
use paypal_rs::data::payment::*;
use paypal_rs::HeaderParams;
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, ResponseTemplate};

/// Reads every order and payment response that PayPal's OpenAPI specs give as an example.
///
/// The examples are from <https://github.com/paypal/paypal-rest-api-specifications> (Apache-2.0).
#[test]
fn spec_examples_deserialize() {
    #[derive(serde::Deserialize)]
    struct Example {
        path: String,
        name: String,
        response: serde_json::Value,
    }

    let examples: Vec<Example> = serde_json::from_str(include_str!("resources/paypal_spec_examples.json")).unwrap();
    let mut failures = Vec::new();
    for Example {
        path,
        name,
        mut response,
    } in examples
    {
        // The order examples leave out the status, which every real response has.
        if path.starts_with("/v2/checkout/orders") && response.get("status").is_none() {
            response["status"] = json!("CREATED");
        }
        let result = match path.as_str() {
            p if p.starts_with("/v2/checkout/orders") => serde_json::from_value::<Order>(response).map(drop),
            p if p.ends_with("/refund") || p.contains("/refunds/") => {
                serde_json::from_value::<Refund>(response).map(drop)
            }
            p if p.ends_with("/capture") || p.contains("/captures/") => {
                serde_json::from_value::<Capture>(response).map(drop)
            }
            _ => serde_json::from_value::<Authorization>(response).map(drop),
        };
        if let Err(error) = result {
            failures.push(format!("{path} {name}: {error}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[tokio::test]
async fn partial_refund() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v2/payments/captures/CAP1/refund"))
        .and(header("PayPal-Request-Id", "refund-1"))
        .and(body_json(
            json!({ "amount": { "currency_code": "EUR", "value": "2.50" } }),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": "REF1", "status": "COMPLETED" })))
        .mount(&server)
        .await;

    let payload = RefundPayloadBuilder::default().amount(Money::eur("2.50")).build()?;
    let headers = HeaderParams {
        request_id: Some("refund-1".to_string()),
        ..Default::default()
    };
    let refund = client
        .execute_ext(&RefundCapturedPayment::new("CAP1", payload), headers)
        .await?;
    assert_eq!(refund.status, RefundStatus::Completed);
    Ok(())
}

#[tokio::test]
async fn void_without_body() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v2/payments/authorizations/AUTH1/void"))
        .and(header("Content-Type", "application/json"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    assert!(client.execute(&VoidAuthorizedPayment::new("AUTH1")).await?.is_none());
    Ok(())
}

#[test]
fn enum_names_match_the_api() {
    let order: Order = serde_json::from_value(json!({
        "id": "ORDER1",
        "status": "PAYER_ACTION_REQUIRED",
        "payment_source": { "card": { "brand": "JCB" } },
        "links": [{ "href": "https://www.sandbox.paypal.com/checkoutnow?token=ORDER1", "rel": "payer-action" }]
    }))
    .unwrap();
    assert_eq!(order.status, OrderStatus::PayerActionRequired);
    assert_eq!(
        order.approval_url(),
        Some("https://www.sandbox.paypal.com/checkoutnow?token=ORDER1")
    );
    let brand = order.payment_source.unwrap().card.unwrap().brand;
    assert!(matches!(brand, Some(CardBrand::JCB)));

    assert_eq!(json!(PaymentTermType::Net10), json!("NET_10"));
    assert_eq!(json!(TaxIdType::BR_CPF), json!("BR_CPF"));

    let new_brand: CardBrand = serde_json::from_value(json!("NOT_YET_INVENTED")).unwrap();
    assert!(matches!(new_brand, CardBrand::Unknown));
}
