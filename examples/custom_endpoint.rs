//! Calls an api that this crate does not cover, by implementing `Endpoint` for it.

use color_eyre::Result;
use paypal_rs::{common::PageQuery, Client, Endpoint, PaypalEnv};
use serde::Deserialize;
use std::borrow::Cow;

/// Lists the disputes of the account.
///
/// <https://developer.paypal.com/docs/api/customer-disputes/v1/#disputes_list>
struct ListDisputes {
    query: PageQuery,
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
    type Query = PageQuery;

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

    let client = Client::new(
        std::env::var("PAYPAL_CLIENTID")?,
        std::env::var("PAYPAL_SECRET")?,
        PaypalEnv::Sandbox,
    );

    let query = PageQuery::new().page_size(10);
    for dispute in client.execute(&ListDisputes { query }).await?.items {
        println!("{}: {}", dispute.dispute_id, dispute.status);
    }

    Ok(())
}
