//! Calls an api that this crate does not cover, by implementing `Endpoint` for it.

use color_eyre::Result;
use paypal_rs::{Client, Endpoint, PaypalEnv};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// Shows the profile of the account that the app belongs to.
///
/// <https://developer.paypal.com/docs/api/identity/v1/#userinfo_get>
struct ShowUserInfo;

#[derive(Debug, Serialize)]
struct Schema {
    schema: &'static str,
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    user_id: String,
}

impl Endpoint for ShowUserInfo {
    type Query = Schema;

    type Body = ();

    type Response = UserInfo;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Borrowed("/v1/identity/openidconnect/userinfo")
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::GET
    }

    fn query(&self) -> Option<Self::Query> {
        Some(Schema { schema: "openid" })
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

    let user = client.execute(&ShowUserInfo).await?;
    println!("{}", user.user_id);

    Ok(())
}
