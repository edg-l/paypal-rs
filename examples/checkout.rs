//! Creates an order in the sandbox, waits until the buyer approved it, and captures the payment.

use color_eyre::Result;
use paypal_rs::{api::orders::*, data::orders::*, Client, PaypalEnv};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let clientid = std::env::var("PAYPAL_CLIENTID")?;
    let secret = std::env::var("PAYPAL_SECRET")?;
    let client = Client::new(clientid, secret, PaypalEnv::Sandbox);

    let context = PaypalExperienceContextBuilder::default()
        .brand_name("Mug shop")
        .return_url("https://example.com/return")
        .cancel_url("https://example.com/cancel")
        .user_action(UserAction::PayNow)
        .build()?;
    let wallet = PaypalWalletBuilder::default().experience_context(context).build()?;
    let payload = OrderPayloadBuilder::default()
        .intent(Intent::Capture)
        .purchase_units(vec![PurchaseUnit::new(Amount::eur("10.00"))])
        .payment_source(OrderPaymentSourceBuilder::default().paypal(wallet).build()?)
        .build()?;
    let order = client.execute(&CreateOrder::new(payload)).await?;

    println!("Approve the payment with a sandbox buyer, then press enter:");
    println!("{}", order.approval_url().unwrap_or("no approval needed"));
    std::io::stdin().read_line(&mut String::new())?;

    let order = client.execute(&CaptureOrder::new(&order.id)).await?;
    for capture in order.captures() {
        println!("Captured {}: {:?}", capture.id, capture.status);
    }

    Ok(())
}
