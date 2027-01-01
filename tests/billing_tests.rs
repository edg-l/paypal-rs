//! Tests the requests of the subscriptions, payment method tokens and payouts apis.

mod common;

use paypal_rs::{payouts::*, subscriptions::*, vault::*};
use serde_json::json;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn create_plan() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/billing/plans"))
        .and(body_json(json!({
            "product_id": "PROD-1",
            "name": "Monthly",
            "billing_cycles": [{
                "frequency": { "interval_unit": "MONTH" },
                "tenure_type": "REGULAR",
                "sequence": 1,
                "pricing_scheme": { "fixed_price": { "currency_code": "EUR", "value": "5.00" } },
                "total_cycles": 0
            }],
            "payment_preferences": { "payment_failure_threshold": 3 }
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": "P-1", "status": "ACTIVE" })))
        .mount(&server)
        .await;

    let payload = PlanPayload::new("PROD-1", "Monthly", [BillingCycle::monthly(Money::eur("5.00"))])
        .payment_preferences(PaymentPreferences::new().payment_failure_threshold(3));
    let plan = client.execute(&CreatePlan::new(payload)).await?;
    assert_eq!(plan.status, Some(PlanStatus::Active));
    Ok(())
}

#[tokio::test]
async fn cancel_subscription() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/billing/subscriptions/I-1/cancel"))
        .and(body_json(json!({ "reason": "Too expensive" })))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    client.execute(&CancelSubscription::new("I-1", "Too expensive")).await?;
    Ok(())
}

#[tokio::test]
async fn save_payment_method() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/v3/vault/payment-tokens"))
        .and(body_json(
            json!({ "payment_source": { "token": { "id": "SETUP1", "type": "SETUP_TOKEN" } } }),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "TOKEN1",
            "payment_source": { "card": { "brand": "VISA", "last_digits": "1111" } }
        })))
        .mount(&server)
        .await;

    let payload = PaymentTokenPayload::from_setup_token("SETUP1");
    assert_eq!(client.execute(&CreatePaymentToken::new(payload)).await?.id, "TOKEN1");
    Ok(())
}

#[tokio::test]
async fn payout_and_its_second_page() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    let header = json!({ "payout_batch_id": "BATCH1", "batch_status": "PENDING" });
    Mock::given(method("POST"))
        .and(path("/v1/payments/payouts"))
        .and(body_json(json!({
            "sender_batch_header": { "sender_batch_id": "january" },
            "items": [{
                "receiver": "someone@example.com",
                "amount": { "currency": "EUR", "value": "3.00" },
                "recipient_type": "EMAIL"
            }]
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "batch_header": header })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/payments/payouts/BATCH1"))
        .and(query_param("page", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "batch_header": header })))
        .mount(&server)
        .await;

    let item = PayoutItemPayload::to_email("someone@example.com", Money::eur("3.00"));
    let payload = PayoutPayload::new(SenderBatchHeader::new().sender_batch_id("january"), [item]);
    let payout = client.execute(&CreatePayout::new(payload)).await?;

    let second = GetPayout::new(payout.batch_header.payout_batch_id).query(PageQuery::new().page(2));
    let batch = client.execute(&second).await?;
    assert!(batch.items.is_empty());
    Ok(())
}

#[tokio::test]
async fn fetch_all_pages() -> color_eyre::Result<()> {
    let (server, client) = common::start().await;
    for page in 1..=3 {
        Mock::given(method("GET"))
            .and(path("/v1/billing/plans"))
            .and(query_param("product_id", "PROD-1"))
            .and(query_param("total_required", "true"))
            .and(query_param("page", page.to_string()))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "plans": [{ "id": format!("P-{page}") }], "total_pages": 3 })),
            )
            .expect(1)
            .mount(&server)
            .await;
    }

    let list = ListPlans::new().query(PlanQuery::new().product_id("PROD-1"));
    let plans = client.fetch_all(&list).await?;
    let ids: Vec<_> = plans.iter().map(|plan| plan.id.as_str()).collect();
    assert_eq!(ids, ["P-1", "P-2", "P-3"]);
    Ok(())
}
