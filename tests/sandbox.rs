//! Calls the real sandbox of PayPal with the PAYPAL_CLIENTID and PAYPAL_SECRET of the environment or a `.env` file.
//!
//! Run it with `cargo test --test sandbox -- --ignored`. It deletes or cancels what it creates where PayPal allows that.

use color_eyre::Result;
use paypal_rs::api::{invoice::*, orders::*, products::*, subscriptions::*, vault::*, webhooks::*};
use paypal_rs::data::common::{Currency, Money, PageQuery, PatchOperation};
use paypal_rs::data::{invoice, orders::*, products::*, subscriptions::*, vault::*, webhooks::*};
use paypal_rs::{Client, PaypalEnv, Query};
use serde_json::json;

const RETURN_URL: &str = "https://example.com/return";
const CANCEL_URL: &str = "https://example.com/cancel";

fn client() -> Client {
    dotenvy::dotenv().ok();
    let variable = |name| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    Client::new(
        variable("PAYPAL_CLIENTID"),
        variable("PAYPAL_SECRET"),
        PaypalEnv::Sandbox,
    )
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn order() -> Result<()> {
    let client = client();
    let context = PaypalExperienceContextBuilder::default()
        .return_url(RETURN_URL)
        .cancel_url(CANCEL_URL)
        .user_action(UserAction::PayNow)
        .build()?;
    let wallet = PaypalWalletBuilder::default().experience_context(context).build()?;
    let payload = OrderPayloadBuilder::default()
        .intent(Intent::Capture)
        .purchase_units(vec![PurchaseUnit::new(Amount::eur("10.00"))])
        .payment_source(OrderPaymentSourceBuilder::default().paypal(wallet).build()?)
        .build()?;
    let order = client.execute(&CreateOrder::new(payload)).await?;
    assert_eq!(order.status, OrderStatus::PayerActionRequired);
    assert!(order.approval_url().is_some());

    let change = PatchOperation::replace(
        "/purchase_units/@reference_id=='default'/amount",
        json!({ "currency_code": "EUR", "value": "12.00" }),
    );
    client.execute(&UpdateOrder::new(&order.id, vec![change])).await?;
    let order = client.execute(&ShowOrderDetails::new(&order.id)).await?;
    let amount = order.purchase_units.unwrap()[0].amount.clone().unwrap();
    assert_eq!(amount.value, "12.00");
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn subscription() -> Result<()> {
    let client = client();
    let product = ProductPayloadBuilder::default()
        .name("paypal-rs test")
        .product_type(ProductType::Digital)
        .build()?;
    let product = client.execute(&CreateProduct::new(product)).await?;
    client.execute(&GetProduct::new(&product.id)).await?;
    client.execute(&ListProducts::new(PageQuery::default())).await?;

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
    let plan = PlanPayloadBuilder::default()
        .product_id(&product.id)
        .name("Monthly")
        .billing_cycles(vec![monthly])
        .payment_preferences(PaymentPreferences::default())
        .build()?;
    let plan = client.execute(&CreatePlan::new(plan)).await?;

    let context = SubscriptionContextBuilder::default()
        .return_url(RETURN_URL)
        .cancel_url(CANCEL_URL)
        .build()?;
    let payload = SubscriptionPayloadBuilder::default()
        .plan_id(&plan.id)
        .application_context(context)
        .build()?;
    let subscription = client.execute(&CreateSubscription::new(payload)).await?;
    assert_eq!(subscription.status, SubscriptionStatus::ApprovalPending);
    assert!(subscription.approval_url().is_some());
    client.execute(&GetSubscription::new(&subscription.id)).await?;

    client.execute(&DeactivatePlan::new(&plan.id)).await?;
    let plan = client.execute(&GetPlan::new(&plan.id)).await?;
    assert_eq!(plan.status, Some(PlanStatus::Inactive));
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn webhook() -> Result<()> {
    let client = client();
    let url = format!("https://example.com/paypal-rs/{}", std::process::id());
    let payload = WebhookPayload::new(&url, ["PAYMENT.CAPTURE.COMPLETED"]);
    let webhook = client.execute(&CreateWebhook::new(payload)).await?;
    let listed = client.execute(&ListWebhooks::new()).await?;
    client.execute(&DeleteWebhook::new(&webhook.id)).await?;
    assert!(listed.webhooks.iter().any(|other| other.id == webhook.id));

    assert!(!client.execute(&ListEventTypes::new()).await?.event_types.is_empty());
    for event in client
        .execute(&ListWebhookEvents::new(EventQuery::default()))
        .await?
        .events
    {
        event.typed_resource()?;
    }
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn setup_token() -> Result<()> {
    let client = client();
    let context = SetupContextBuilder::default()
        .return_url(RETURN_URL)
        .cancel_url(CANCEL_URL)
        .build()?;
    let wallet = SetupWalletBuilder::default()
        .usage_type(UsageType::Merchant)
        .experience_context(context)
        .build()?;
    let source = SetupPaymentSourceBuilder::default().paypal(wallet).build()?;
    let payload = SetupTokenPayloadBuilder::default().payment_source(source).build()?;
    let token = client.execute(&CreateSetupToken::new(payload)).await?;
    assert_eq!(token.status, Some(SetupTokenStatus::PayerActionRequired));
    assert!(token.approval_url().is_some());
    client.execute(&GetSetupToken::new(&token.id)).await?;
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn invoice() -> Result<()> {
    let client = client();
    let payload = invoice::InvoicePayloadBuilder::default()
        .detail(
            invoice::InvoiceDetailBuilder::default()
                .currency_code(Currency::EUR)
                .build()?,
        )
        .items(vec![invoice::ItemBuilder::default()
            .name("Mug")
            .unit_amount(Money::eur("10.00"))
            .quantity("1")
            .build()?])
        .build()?;
    let draft = client.execute(&CreateDraftInvoice::new(payload)).await?;
    client.execute(&GetInvoice::new(&draft.id)).await?;
    client.execute(&ListInvoices::new(Query::default())).await?;
    client.execute(&DeleteInvoice::new(&draft.id)).await?;
    Ok(())
}
