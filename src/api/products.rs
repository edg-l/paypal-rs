//! Create and manage the products that subscription plans are made for.
//!
//! Reference: <https://developer.paypal.com/docs/api/catalog-products/v1/>

use crate::{
    data::{common::*, products::*},
    endpoint::endpoint,
};

endpoint! {
    /// Creates a product.
    POST "/v1/catalogs/products" => Product,
    CreateProduct {
        body payload: ProductPayload,
    }
}

endpoint! {
    /// Lists products. The items lack some fields of a product.
    GET "/v1/catalogs/products" => ProductList,
    ListProducts {
        query query: PageQuery,
    }
}

endpoint! {
    /// Shows details for a product, by ID.
    GET "/v1/catalogs/products/{}" => Product,
    GetProduct {
        path product_id: "The id of the product.",
    }
}

endpoint! {
    /// Updates the description, category, image url or home url of a product.
    PATCH "/v1/catalogs/products/{}" => (),
    UpdateProduct {
        path product_id: "The id of the product.",
        body operations: Vec<PatchOperation>,
    }
}
