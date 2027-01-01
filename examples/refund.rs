//! Refunds a captured payment in the sandbox: `cargo run --example refund -- CAPTURE_ID [AMOUNT IN EUR]`

use color_eyre::{eyre::eyre, Result};
use paypal_rs::{payments::*, Client, PaypalEnv, ResponseError};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let capture_id = std::env::args().nth(1).ok_or_else(|| eyre!("give the capture id"))?;
    let client = Client::new(
        std::env::var("PAYPAL_CLIENTID")?,
        std::env::var("PAYPAL_SECRET")?,
        PaypalEnv::Sandbox,
    );

    // PayPal makes the refund once per request id, which makes it safe to run this again after a network error.
    let mut refund = RefundCapturedPayment::new(&capture_id).request_id(format!("refund-{capture_id}"));
    if let Some(amount) = std::env::args().nth(2) {
        refund = refund.payload(RefundPayload::partial(Money::eur(amount)));
    }

    match client.execute(&refund).await {
        Ok(refund) => println!("Refund {}: {:?}", refund.id, refund.status),
        Err(ResponseError::ApiError(error)) => println!("PayPal refused: {error}"),
        Err(error) => return Err(error.into()),
    }

    Ok(())
}
