//! Creates an order in the sandbox, waits until the buyer approved it, and captures the payment.

use color_eyre::Result;
use paypal_rs::{Client, PaypalEnv, orders::*};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let client = Client::new(
        std::env::var("PAYPAL_CLIENTID")?,
        std::env::var("PAYPAL_SECRET")?,
        PaypalEnv::Sandbox,
    );

    let payload =
        OrderPayload::capture(Money::eur("10.00")).paypal("https://example.com/return", "https://example.com/cancel");
    let order = client.execute(&CreateOrder::new(payload)).await?;

    println!("Approve the payment with a sandbox buyer, then press enter:");
    println!("{}", order.approval_url().unwrap_or("no approval needed"));
    std::io::stdin().read_line(&mut String::new())?;

    let capture = CaptureOrder::new(&order.id).request_id(format!("capture-{}", order.id));
    match client.execute(&capture).await {
        Ok(order) => {
            for capture in order.captures() {
                println!("Captured {}: {:?}", capture.id, capture.status);
            }
        }
        Err(error) if error.issue() == Some("ORDER_NOT_APPROVED") => println!("The buyer did not approve the payment."),
        Err(error) if error.issue() == Some("INSTRUMENT_DECLINED") => {
            println!("The payment was declined. Send the buyer to the approval page again to pick another card.")
        }
        Err(error) => return Err(error.into()),
    }

    Ok(())
}
