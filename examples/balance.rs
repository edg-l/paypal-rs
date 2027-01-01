//! Shows the balances of a sandbox account and its transactions of the last 30 days.

use color_eyre::Result;
use paypal_rs::{Client, PaypalEnv, reports::*};

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let client = Client::new(
        std::env::var("PAYPAL_CLIENTID")?,
        std::env::var("PAYPAL_SECRET")?,
        PaypalEnv::Sandbox,
    );

    for balance in client.execute(&ListBalances::new()).await?.balances {
        println!("{} {}", balance.total_balance.value, balance.currency);
    }

    let now = chrono::DateTime::from(std::time::SystemTime::now());
    let search = TransactionSearch::new(now - chrono::TimeDelta::days(30), now);
    for transaction in client.fetch_all(&SearchTransactions::new(search)).await? {
        if let Some(info) = transaction.transaction_info {
            println!("{:?} {:?}", info.transaction_id, info.transaction_amount);
        }
    }

    Ok(())
}
