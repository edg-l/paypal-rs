//! Calls the real sandbox of PayPal with the PAYPAL_CLIENTID and PAYPAL_SECRET of the environment or a `.env` file.
//!
//! Run it with `cargo test --test sandbox -- --ignored`. It deletes or cancels what it creates where PayPal allows that.

use color_eyre::Result;
use paypal_rs::{invoices, orders::*, subscriptions::*, vault::*, webhooks::*, Client, PaypalEnv};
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
    let payload = OrderPayload::capture(Money::eur("10.00")).paypal(RETURN_URL, CANCEL_URL);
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
    let product = ProductPayload::new("paypal-rs test", ProductType::Digital);
    let product = client.execute(&CreateProduct::new(product)).await?;
    client.execute(&GetProduct::new(&product.id)).await?;
    let products = client.fetch_all(&ListProducts::new()).await?;
    assert!(products.iter().any(|other| other.id == product.id));

    let cycles = [
        BillingCycle::free_trial(IntervalUnit::Week, 2),
        BillingCycle::monthly(Money::eur("5.00")).sequence(2),
    ];
    let plan = PlanPayload::new(&product.id, "Monthly", cycles);
    let plan = client.execute(&CreatePlan::new(plan)).await?;

    let context = SubscriptionContext::new(RETURN_URL, CANCEL_URL);
    let payload = SubscriptionPayload::new(&plan.id).application_context(context);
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
    let payload = WebhookPayload::new(url, ["PAYMENT.CAPTURE.COMPLETED"]);
    let webhook = client.execute(&CreateWebhook::new(payload)).await?;
    let listed = client.execute(&ListWebhooks::new()).await?;
    client.execute(&DeleteWebhook::new(&webhook.id)).await?;
    assert!(listed.webhooks.iter().any(|other| other.id == webhook.id));

    assert!(!client.execute(&ListEventTypes::new()).await?.event_types.is_empty());
    for event in client.execute(&ListWebhookEvents::new()).await?.events {
        event.typed_resource()?;
    }
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn setup_token() -> Result<()> {
    let client = client();
    let payload = SetupTokenPayload::paypal(RETURN_URL, CANCEL_URL);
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
    let payload = invoices::InvoicePayload::new(
        invoices::InvoiceDetail::new(Currency::EUR),
        [invoices::Item::new("Mug", "1", Money::eur("10.00"))],
    );
    let draft = client.execute(&invoices::CreateDraftInvoice::new(payload)).await?;
    client.execute(&invoices::GetInvoice::new(&draft.id)).await?;
    client.execute(&invoices::ListInvoices::new()).await?;
    client.execute(&invoices::DeleteInvoice::new(&draft.id)).await?;
    Ok(())
}
