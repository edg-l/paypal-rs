//! Creates an invoice in the sandbox and sends it.

use color_eyre::Result;
use paypal_rs::{Client, PaypalEnv, invoices::*};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let client = Client::new(
        std::env::var("PAYPAL_CLIENTID")?,
        std::env::var("PAYPAL_SECRET")?,
        PaypalEnv::Sandbox,
    );

    let payload = InvoicePayload::new(
        InvoiceDetail::new(Currency::EUR),
        [Item::new("Mug", "2", Money::eur("10.00"))],
    )
    .primary_recipients([RecipientInfo::from_email("buyer@example.com")])
    .invoicer(InvoicerInfo::new().name(Name::new().full_name("Test Person")));

    let invoice = client.execute(&CreateDraftInvoice::new(payload)).await?;
    println!("Created the draft {}", invoice.id);

    let link = client.execute(&SendInvoice::new(&invoice.id)).await?;
    println!("Sent it: {}", link.href);

    Ok(())
}
