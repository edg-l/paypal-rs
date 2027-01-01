//! Calls an api that this crate does not cover, by implementing `Endpoint` for it.

use color_eyre::Result;
use paypal_rs::{endpoint::Endpoint, Client, PaypalEnv, Query};
use serde::Deserialize;
use std::borrow::Cow;

/// Lists the disputes of the account.
///
/// <https://developer.paypal.com/docs/api/customer-disputes/v1/#disputes_list>
struct ListDisputes {
    query: Query,
}

#[derive(Debug, Deserialize)]
struct DisputeList {
    #[serde(default)]
    items: Vec<Dispute>,
}

#[derive(Debug, Deserialize)]
struct Dispute {
    dispute_id: String,
    status: String,
}

impl Endpoint for ListDisputes {
    type Query = Query;

    type Body = ();

    type Response = DisputeList;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Borrowed("/v1/customer/disputes")
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::GET
    }

    fn query(&self) -> Option<Self::Query> {
        Some(self.query.clone())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let clientid = std::env::var("PAYPAL_CLIENTID")?;
    let secret = std::env::var("PAYPAL_SECRET")?;
    let client = Client::new(clientid, secret, PaypalEnv::Sandbox);

    let query = Query {
        page_size: Some(10),
        ..Default::default()
    };
    for dispute in client.execute(&ListDisputes { query }).await?.items {
        println!("{}: {}", dispute.dispute_id, dispute.status);
    }

    Ok(())
}
