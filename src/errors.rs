//! Errors created by this crate.
use crate::data::common::LinkDescription;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// A paypal api response error.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PaypalError {
    /// The error name. Empty on Identity errors, which set `error` instead.
    pub name: String,
    /// The error message.
    pub message: Option<String>,
    /// Paypal debug id
    pub debug_id: Option<String>,
    /// Error details
    pub details: Vec<HashMap<String, String>>,
    /// Only available on Identity errors
    pub error: Option<String>,
    /// Only available on Identity errors
    pub error_description: Option<String>,
    /// Links with more information about the error.
    pub links: Vec<LinkDescription>,
}

impl fmt::Display for PaypalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:#?}", self)
    }
}

impl Error for PaypalError {}

/// A response error, it may be paypal related or an error related to the http request itself.
#[derive(Debug)]
#[non_exhaustive]
pub enum ResponseError {
    /// A paypal api error.
    ApiError(Box<PaypalError>),
    /// A http error.
    HttpError(reqwest::Error),
    /// A successful response whose body does not match the expected type.
    DecodeError(serde_json::Error),
    /// An error response that is not a paypal api error, such as the html page of a gateway.
    UnexpectedResponse {
        /// The http status.
        status: reqwest::StatusCode,
        /// The response body.
        body: String,
    },
}

impl fmt::Display for ResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResponseError::ApiError(e) => write!(f, "{}", e),
            ResponseError::HttpError(e) => write!(f, "{}", e),
            ResponseError::DecodeError(e) => write!(f, "could not decode the response: {}", e),
            ResponseError::UnexpectedResponse { status, body } => {
                write!(f, "unexpected response with status {}: {}", status, body)
            }
        }
    }
}

impl Error for ResponseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ResponseError::ApiError(e) => Some(e.as_ref()),
            ResponseError::HttpError(e) => Some(e),
            ResponseError::DecodeError(e) => Some(e),
            ResponseError::UnexpectedResponse { .. } => None,
        }
    }
}

// Implemented so we can use ? directly on it.
impl From<PaypalError> for ResponseError {
    fn from(e: PaypalError) -> Self {
        ResponseError::ApiError(Box::new(e))
    }
}

// Implemented so we can use ? directly on it.
impl From<reqwest::Error> for ResponseError {
    fn from(e: reqwest::Error) -> Self {
        ResponseError::HttpError(e)
    }
}

/// When a currency is invalid.
#[derive(Debug)]
pub struct InvalidCurrencyError(pub String);

impl fmt::Display for InvalidCurrencyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is not a valid currency", self.0)
    }
}

impl Error for InvalidCurrencyError {}

/// When a country is invalid.
#[derive(Debug)]
pub struct InvalidCountryError(pub String);

impl fmt::Display for InvalidCountryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is not a valid country", self.0)
    }
}

impl Error for InvalidCountryError {}
