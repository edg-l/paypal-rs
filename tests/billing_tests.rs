//! Tests the requests of the subscriptions, payment method tokens and payouts apis.

mod common;

use paypal_rs::api::{payouts::*, subscriptions::*, vault::*};
use paypal_rs::data::common::{Currency, Money, PageQueryBuilder};
use paypal_rs::data::{payouts::*, subscriptions::*, vault::*};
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

    let monthly = BillingCycleBuilder::default()
        .frequency(FrequencyBuilder::default().interval_unit(IntervalUnit::Month).build()?)
        .tenure_type(TenureType::Regular)
        .sequence(1u32)
        .pricing_scheme(
            PricingSchemeBuilder::default()
                .fixed_price(Money::eur("5.00"))
                .build()?,
        )
        .total_cycles(0u32)
        .build()?;
    let payload = PlanPayloadBuilder::default()
        .product_id("PROD-1")
        .name("Monthly")
        .billing_cycles(vec![monthly])
        .payment_preferences(
            PaymentPreferencesBuilder::default()
                .payment_failure_threshold(3u32)
                .build()?,
        )
        .build()?;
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

    let reason = SubscriptionReason::new("Too expensive");
    client.execute(&CancelSubscription::new("I-1", reason)).await?;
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

    let item = PayoutItemPayloadBuilder::default()
        .receiver("someone@example.com")
        .amount(PayoutAmount::new(Currency::EUR, "3.00"))
        .recipient_type(RecipientType::Email)
        .build()?;
    let payload = PayoutPayloadBuilder::default()
        .sender_batch_header(SenderBatchHeaderBuilder::default().sender_batch_id("january").build()?)
        .items(vec![item])
        .build()?;
    let payout = client.execute(&CreatePayout::new(payload)).await?;

    let query = PageQueryBuilder::default().page(2u32).build()?;
    let batch = client
        .execute(&GetPayout::new(payout.batch_header.payout_batch_id, query))
        .await?;
    assert!(batch.items.is_empty());
    Ok(())
}
