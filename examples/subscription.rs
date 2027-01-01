//! Creates a product, a monthly plan and a subscription in the sandbox.

use color_eyre::Result;
use paypal_rs::{
    api::{products::*, subscriptions::*},
    data::{common::Money, products::*, subscriptions::*},
    Client, PaypalEnv,
};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let clientid = std::env::var("PAYPAL_CLIENTID")?;
    let secret = std::env::var("PAYPAL_SECRET")?;
    let client = Client::new(clientid, secret, PaypalEnv::Sandbox);

    // A real application creates the product and the plan once, and keeps the id of the plan.
    let product = ProductPayloadBuilder::default()
        .name("Newsletter")
        .product_type(ProductType::Digital)
        .build()?;
    let product = client.execute(&CreateProduct::new(product)).await?;

    let monthly = BillingCycleBuilder::default()
        .frequency(FrequencyBuilder::default().interval_unit(IntervalUnit::Month).build()?)
        .tenure_type(TenureType::Regular)
        .sequence(1u32)
        .pricing_scheme(
            PricingSchemeBuilder::default()
                .fixed_price(Money::eur("5.00"))
                .build()?,
        )
        // 0 repeats it until the subscription is cancelled.
        .total_cycles(0u32)
        .build()?;
    let plan = PlanPayloadBuilder::default()
        .product_id(product.id)
        .name("Monthly")
        .billing_cycles(vec![monthly])
        .payment_preferences(PaymentPreferences::default())
        .build()?;
    let plan = client.execute(&CreatePlan::new(plan)).await?;

    let context = SubscriptionContextBuilder::default()
        .return_url("https://example.com/return")
        .cancel_url("https://example.com/cancel")
        .user_action(SubscriptionUserAction::SubscribeNow)
        .build()?;
    let payload = SubscriptionPayloadBuilder::default()
        .plan_id(plan.id)
        .application_context(context)
        .build()?;
    let subscription = client.execute(&CreateSubscription::new(payload)).await?;
    println!("Subscription {} is {:?}", subscription.id, subscription.status);
    println!("Approve it with a sandbox buyer: {:?}", subscription.approval_url());

    Ok(())
}
