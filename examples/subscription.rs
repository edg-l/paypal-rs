//! Creates a product, a monthly plan and a subscription in the sandbox.

use color_eyre::Result;
use paypal_rs::{Client, PaypalEnv, subscriptions::*};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let client = Client::new(
        std::env::var("PAYPAL_CLIENTID")?,
        std::env::var("PAYPAL_SECRET")?,
        PaypalEnv::Sandbox,
    );

    // A real application creates the product and the plan once, and keeps the id of the plan.
    let product = ProductPayload::new("Newsletter", ProductType::Digital);
    let product = client.execute(&CreateProduct::new(product)).await?;

    let cycles = [
        BillingCycle::free_trial(IntervalUnit::Week, 2),
        BillingCycle::monthly(Money::eur("5.00")).sequence(2),
    ];
    let plan = PlanPayload::new(product.id, "Monthly", cycles);
    let plan = client.execute(&CreatePlan::new(plan)).await?;

    let context = SubscriptionContext::new("https://example.com/return", "https://example.com/cancel")
        .user_action(SubscriptionUserAction::SubscribeNow);
    let payload = SubscriptionPayload::new(plan.id).application_context(context);
    let subscription = client.execute(&CreateSubscription::new(payload)).await?;
    println!("Subscription {} is {:?}", subscription.id, subscription.status);
    println!("Approve it with a sandbox buyer: {:?}", subscription.approval_url());

    Ok(())
}
