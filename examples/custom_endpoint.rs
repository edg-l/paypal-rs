//! Calls an api that this crate does not cover, by implementing `Endpoint` for it.

use color_eyre::Result;
use paypal_rs::{endpoint::Endpoint, Client, PaypalEnv, Query};
use serde::Deserialize;
use std::borrow::Cow;

/// Lists the products of the catalog.
///
/// <https://developer.paypal.com/docs/api/catalog-products/v1/#products_list>
struct ListProducts {
    query: Query,
}

#[derive(Debug, Deserialize)]
struct ProductList {
    #[serde(default)]
    products: Vec<Product>,
}

#[derive(Debug, Deserialize)]
struct Product {
    id: String,
    name: String,
}

impl Endpoint for ListProducts {
    type Query = Query;

    type Body = ();

    type Response = ProductList;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Borrowed("/v1/catalogs/products")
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
    for product in client.execute(&ListProducts { query }).await?.products {
        println!("{}: {}", product.id, product.name);
    }

    Ok(())
}
