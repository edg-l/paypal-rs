//! This module contains the endpoint trait used to implemented api endpoints.

use serde::{de::DeserializeOwned, Serialize};
use std::borrow::Cow;

/// A trait implemented by api endpoints.
pub trait Endpoint {
    /// The serializable query type.
    type Query: Serialize;
    /// The serializable body type.
    type Body: Serialize;
    /// The deserializable response type.
    type Response: DeserializeOwned;

    /// The endpoint relative path. Must start with a `/`
    fn relative_path(&self) -> Cow<'_, str>;

    /// The request method of this endpoint.
    fn method(&self) -> reqwest::Method;

    /// The query to be used when calling this endpoint.
    fn query(&self) -> Option<Self::Query> {
        None
    }

    /// The body to be used when calling this endpoint.
    fn body(&self) -> Option<Self::Body> {
        None
    }
}

/// Defines a type and its [Endpoint] implementation from the method, the path and the response.
///
/// Each `{}` of the path takes one of the `path` fields, in order.
macro_rules! endpoint {
    (
        $(#[$doc:meta])*
        $method:ident $path:literal => $response:ty,
        $name:ident {
            $(path $id:ident: $id_doc:literal,)*
            $(query $query:ident: $query_ty:ty,)?
            $(body $body:ident: $body_ty:ty,)?
        }
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            $(#[doc = $id_doc] pub $id: String,)*
            $(/// The query.
            pub $query: $query_ty,)?
            $(/// The payload.
            pub $body: $body_ty,)?
        }

        impl $name {
            /// New constructor.
            #[allow(clippy::new_without_default)]
            pub fn new($($id: impl ToString,)* $($query: $query_ty,)? $($body: $body_ty,)?) -> Self {
                Self {
                    $($id: $id.to_string(),)*
                    $($query,)?
                    $($body,)?
                }
            }
        }

        impl $crate::endpoint::Endpoint for $name {
            type Query = $crate::endpoint::endpoint!(@type $($query_ty)?);

            type Body = $crate::endpoint::endpoint!(@type $($body_ty)?);

            type Response = $response;

            fn relative_path(&self) -> std::borrow::Cow<'_, str> {
                format!($path $(, self.$id)*).into()
            }

            fn method(&self) -> reqwest::Method {
                reqwest::Method::$method
            }

            $(fn query(&self) -> Option<Self::Query> {
                Some(self.$query.clone())
            })?

            $(fn body(&self) -> Option<Self::Body> {
                Some(self.$body.clone())
            })?
        }
    };
    (@type) => { () };
    (@type $ty:ty) => { $ty };
}

pub(crate) use endpoint;
