//! This module contains the endpoint trait used to implemented api endpoints.

use serde::{Serialize, de::DeserializeOwned};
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

    /// The id by which PayPal recognizes a repeated request, to not perform it twice.
    ///
    /// The client repeats a failed request that has one. Return one only if the documentation of the endpoint lists the
    /// `PayPal-Request-Id` header, because PayPal ignores it elsewhere.
    fn idempotency_key(&self) -> Option<&str> {
        None
    }

    /// Reads the body of a successful response. Only needed for a response that is not json.
    fn read(body: &[u8]) -> Result<Self::Response, serde_json::Error> {
        // The response type `()` holds nothing, and PayPal answers some of its endpoints with a body such as the id.
        // An empty body is read as `null`, which is a `None` for the endpoints that only sometimes have a response.
        if size_of::<Self::Response>() == 0 || body.is_empty() {
            serde_json::from_slice(b"null")
        } else {
            serde_json::from_slice(body)
        }
    }
}

/// An endpoint that returns a list in pages. [Client::fetch_all](crate::Client::fetch_all) collects them.
pub trait PagedEndpoint: Endpoint + Clone {
    /// The items of the list.
    type Item;

    /// Returns the endpoint for the first page.
    fn first_page(self) -> Self;

    /// Returns the items of the response, and the endpoint for the next page if there is one.
    fn next_page(self, response: Self::Response) -> (Vec<Self::Item>, Option<Self>);
}

/// Returns the number of the next page, if the one with the given number is not the last.
pub(crate) fn next_number(page: Option<u32>, items: usize, total_pages: Option<i64>) -> Option<u32> {
    let page = page?;
    let is_last = items == 0 || total_pages.is_some_and(|total| i64::from(page) >= total);
    (!is_last).then_some(page + 1)
}

/// Returns an id as one segment of a [relative path](Endpoint::relative_path), with every special character escaped.
///
/// An id often comes from the browser of the buyer. Without this, one such as `../../v1/other` or `id?` would send the
/// request to a different endpoint.
///
/// ```
/// use paypal_rs::endpoint::path_segment;
///
/// assert_eq!(path_segment("5O190127TN364715T"), "5O190127TN364715T");
/// assert_eq!(path_segment("../x?"), "..%2Fx%3F");
/// ```
pub fn path_segment(id: &str) -> String {
    // A url parser removes the segments `.` and `..` even if their dots are escaped. Escaping the percent sign too
    // leaves them in place, as an id that does not exist.
    if matches!(id, "." | "..") {
        return id.replace('.', "%252E");
    }

    let mut segment = String::with_capacity(id.len());
    for byte in id.bytes() {
        // The unreserved characters of RFC 3986, section 2.3.
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            segment.push(char::from(byte));
        } else {
            segment.push_str(&format!("%{byte:02X}"));
        }
    }
    segment
}

/// Defines a type and its [Endpoint] implementation from the method, the path and the response.
///
/// Each `{}` of the path takes one of the `path` fields, in order. A `default_query` or `default_body` is not part of
/// `new`, and has a method to set it instead. `idempotent` is for endpoints that support the `PayPal-Request-Id` header.
macro_rules! endpoint {
    (
        $(#[$doc:meta])*
        $method:ident $path:literal => $response:ty,
        $name:ident {
            $(path $id:ident: $id_doc:literal,)*
            $(query $query:ident: $query_ty:ty,)?
            $(default_query $d_query:ident: $d_query_ty:ty,)?
            $(body $body:ident: $body_ty:ty,)?
            $(default_body $d_body:ident: $d_body_ty:ty,)?
            $(idempotent $request_id:ident,)?
        }
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $name {
            $(#[doc = $id_doc] pub $id: String,)*
            $(/// The query.
            pub $query: $query_ty,)?
            $(/// The query.
            pub $d_query: $d_query_ty,)?
            $(/// What to send.
            pub $body: $body_ty,)?
            $(/// What to send.
            pub $d_body: $d_body_ty,)?
            $(/// The id by which PayPal recognizes a repeated request.
            pub $request_id: Option<String>,)?
        }

        impl $name {
            /// New constructor.
            #[allow(clippy::new_without_default)]
            pub fn new(
                $($id: impl ToString,)*
                $($query: impl $crate::payload::IntoField<$query_ty>,)?
                $($body: impl $crate::payload::IntoField<$body_ty>,)?
            ) -> Self {
                Self {
                    $($id: $id.to_string(),)*
                    $($query: $query.into_field(),)?
                    $($d_query: Default::default(),)?
                    $($body: $body.into_field(),)?
                    $($d_body: Default::default(),)?
                    $($request_id: None,)?
                }
            }

            $(/// Sets the query.
            pub fn $d_query(mut self, $d_query: $d_query_ty) -> Self {
                self.$d_query = $d_query;
                self
            })?

            $(/// Sets what to send.
            pub fn $d_body(mut self, $d_body: impl $crate::payload::IntoField<$d_body_ty>) -> Self {
                self.$d_body = $d_body.into_field();
                self
            })?

            $(/// Makes it safe to repeat this request, with an id of your choice such as your order number and the action.
            ///
            /// PayPal performs requests with the same id only once. The client repeats the request by itself after
            /// a network or server error, and you can do so later with the same id.
            pub fn $request_id(mut self, $request_id: impl ToString) -> Self {
                self.$request_id = Some($request_id.to_string());
                self
            })?
        }

        impl $crate::endpoint::Endpoint for $name {
            type Query = $crate::endpoint::endpoint!(@type $($query_ty)? $($d_query_ty)?);

            type Body = $crate::endpoint::endpoint!(@type $($body_ty)? $($d_body_ty)?);

            type Response = $response;

            fn relative_path(&self) -> std::borrow::Cow<'_, str> {
                format!($path $(, $crate::endpoint::path_segment(&self.$id))*).into()
            }

            fn method(&self) -> reqwest::Method {
                reqwest::Method::$method
            }

            $(fn query(&self) -> Option<Self::Query> {
                Some(self.$query.clone())
            })?

            $(fn query(&self) -> Option<Self::Query> {
                Some(self.$d_query.clone())
            })?

            $(fn body(&self) -> Option<Self::Body> {
                Some(self.$body.clone())
            })?

            $(fn body(&self) -> Option<Self::Body> {
                Some(self.$d_body.clone())
            })?

            $(fn idempotency_key(&self) -> Option<&str> {
                self.$request_id.as_deref()
            })?
        }
    };
    (@type) => { () };
    (@type $ty:ty) => { $ty };
}

/// Implements [PagedEndpoint] for an endpoint whose query has the fields of a [PageQuery](crate::common::PageQuery).
macro_rules! paged {
    ($name:ident, $item:ty, $items:ident) => {
        impl $crate::endpoint::PagedEndpoint for $name {
            type Item = $item;

            fn first_page(mut self) -> Self {
                self.query.page = Some(1);
                self.query.total_required = Some(true);
                self
            }

            fn next_page(mut self, response: Self::Response) -> (Vec<Self::Item>, Option<Self>) {
                let items = response.$items;
                self.query.page = $crate::endpoint::next_number(self.query.page, items.len(), response.total_pages);
                (items, self.query.page.is_some().then_some(self))
            }
        }
    };
}

pub(crate) use {endpoint, paged};
