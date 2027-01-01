//! Paypal object definitions used by the catalog products api.

use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::LinkDescription;

/// A product to create.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct ProductPayload {
    /// The name of the product.
    pub name: String,
    /// The kind of product.
    #[serde(rename = "type")]
    pub product_type: ProductType,
    /// The id. PayPal makes one if you omit it.
    #[builder(default)]
    pub id: Option<String>,
    /// The description.
    #[builder(default)]
    pub description: Option<String>,
    /// The [category](https://developer.paypal.com/docs/api/catalog-products/v1/#products_create), such as `SOFTWARE`.
    #[builder(default)]
    pub category: Option<String>,
    /// The page of the product's image.
    #[builder(default)]
    pub image_url: Option<String>,
    /// The home page of the product.
    #[builder(default)]
    pub home_url: Option<String>,
}

/// A product, which plans are made for.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Product {
    /// The id of the product.
    pub id: String,
    /// The name of the product.
    pub name: Option<String>,
    /// The kind of product. Missing in lists.
    #[serde(rename = "type")]
    pub product_type: Option<ProductType>,
    /// The description.
    pub description: Option<String>,
    /// The [category](https://developer.paypal.com/docs/api/catalog-products/v1/#products_create), such as `SOFTWARE`.
    pub category: Option<String>,
    /// The page of the product's image.
    pub image_url: Option<String>,
    /// The home page of the product.
    pub home_url: Option<String>,
    /// The date and time of creation.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time of the last update.
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// The kind of product.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ProductType {
    /// Physical goods.
    Physical,
    /// Digital goods.
    Digital,
    /// A service, such as tech support.
    Service,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// A page of products.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProductList {
    /// The products.
    #[serde(default)]
    pub products: Vec<Product>,
    /// The total number of items. Returned only when the query asks for it.
    pub total_items: Option<i64>,
    /// The total number of pages. Returned only when the query asks for it.
    pub total_pages: Option<i64>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}
