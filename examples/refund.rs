//! Refunds a captured payment in the sandbox: `cargo run --example refund -- CAPTURE_ID`

use color_eyre::{eyre::eyre, Result};
use paypal_rs::{
    api::payments::*, data::payment::RefundPayload, errors::ResponseError, Client, HeaderParams, PaypalEnv,
};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let capture_id = std::env::args().nth(1).ok_or_else(|| eyre!("give the capture id"))?;
    let clientid = std::env::var("PAYPAL_CLIENTID")?;
    let secret = std::env::var("PAYPAL_SECRET")?;
    let client = Client::new(clientid, secret, PaypalEnv::Sandbox);

    // PayPal makes the refund once per request id, which makes it safe to run this again after a network error.
    let headers = HeaderParams {
        request_id: Some(format!("refund-{capture_id}")),
        ..Default::default()
    };
    let refund = RefundCapturedPayment::new(&capture_id, RefundPayload::default());

    match client.execute_ext(&refund, headers).await {
        Ok(refund) => println!("Refund {}: {:?}", refund.id, refund.status),
        Err(ResponseError::ApiError(error)) => println!("PayPal refused: {} {:?}", error.name, error.details),
        Err(error) => return Err(error.into()),
    }

    Ok(())
}
