//! Errors created by this crate.
use crate::data::common::LinkDescription;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;
use std::error::Error;
use std::fmt;

/// A paypal api response error.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct PaypalError {
    /// The error name. Empty on Identity errors, which set `error` instead.
    pub name: String,
    /// The error message.
    pub message: Option<String>,
    /// Paypal debug id
    pub debug_id: Option<String>,
    /// Error details
    pub details: Vec<ErrorDetail>,
    /// Only available on Identity errors
    pub error: Option<String>,
    /// Only available on Identity errors
    pub error_description: Option<String>,
    /// Links with more information about the error.
    pub links: Vec<LinkDescription>,
}

impl PaypalError {
    /// Returns PayPal's code for what went wrong, such as `INSTRUMENT_DECLINED` or `ORDER_ALREADY_CAPTURED`.
    ///
    /// <https://developer.paypal.com/api/rest/reference/orders/v2/errors/>
    pub fn issue(&self) -> Option<&str> {
        self.details.iter().find_map(|detail| detail.issue.as_deref())
    }
}

impl fmt::Display for PaypalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = self.error.as_deref().unwrap_or(&self.name);
        write!(f, "{}", name)?;
        if let Some(message) = self.error_description.as_ref().or(self.message.as_ref()) {
            write!(f, ": {}", message)?;
        }
        for detail in &self.details {
            write!(f, "; {}", detail)?;
        }
        if let Some(debug_id) = &self.debug_id {
            write!(f, " (debug id {})", debug_id)?;
        }
        Ok(())
    }
}

/// One of the things that are wrong with a request.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct ErrorDetail {
    /// PayPal's code for what went wrong, such as `INSTRUMENT_DECLINED`.
    pub issue: Option<String>,
    /// The description, which PayPal may change at any time.
    pub description: Option<String>,
    /// The field that is wrong, as a JSON pointer such as `/purchase_units/0/amount`.
    pub field: Option<String>,
    /// The value of the field.
    pub value: Option<serde_json::Value>,
    /// Where the field is, such as `body`.
    pub location: Option<String>,
}

impl fmt::Display for ErrorDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.issue.as_deref().unwrap_or("unknown issue"))?;
        if let Some(field) = &self.field {
            write!(f, " at {}", field)?;
        }
        if let Some(description) = &self.description {
            write!(f, ": {}", description)?;
        }
        Ok(())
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
    /// A value of [HeaderParams](crate::HeaderParams) has a character that a header cannot contain, such as a line break.
    InvalidHeader(reqwest::header::InvalidHeaderValue),
}

impl ResponseError {
    /// Returns PayPal's code for what went wrong, such as `INSTRUMENT_DECLINED` or `ORDER_ALREADY_CAPTURED`.
    ///
    /// Is `None` for an error that did not come from PayPal, and for one without details.
    pub fn issue(&self) -> Option<&str> {
        match self {
            ResponseError::ApiError(error) => error.issue(),
            _ => None,
        }
    }
}

impl fmt::Display for ResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResponseError::ApiError(e) => write!(f, "{}", e),
            ResponseError::HttpError(e) => write!(f, "{}", e),
            ResponseError::InvalidHeader(e) => write!(f, "invalid header parameter: {}", e),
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
            ResponseError::InvalidHeader(e) => Some(e),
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

// Implemented so we can use ? directly on it.
impl From<reqwest::header::InvalidHeaderValue> for ResponseError {
    fn from(e: reqwest::header::InvalidHeaderValue) -> Self {
        ResponseError::InvalidHeader(e)
    }
}

/// Why a request to a webhook was not accepted as an event of PayPal.
#[derive(Debug)]
#[non_exhaustive]
pub enum WebhookError {
    /// The request lacks a header that PayPal always sends.
    MissingHeader(&'static str),
    /// The body is not an event.
    InvalidBody(serde_json::Error),
    /// PayPal did not send this event to this webhook.
    InvalidSignature,
    /// The signature could not be checked.
    Request(ResponseError),
}

impl fmt::Display for WebhookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WebhookError::MissingHeader(name) => write!(f, "the header {} is missing", name),
            WebhookError::InvalidBody(e) => write!(f, "the body is not an event: {}", e),
            WebhookError::InvalidSignature => write!(f, "the signature is not valid"),
            WebhookError::Request(e) => write!(f, "could not check the signature: {}", e),
        }
    }
}

impl Error for WebhookError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            WebhookError::InvalidBody(e) => Some(e),
            WebhookError::Request(e) => Some(e),
            WebhookError::MissingHeader(_) | WebhookError::InvalidSignature => None,
        }
    }
}

// Implemented so we can use ? directly on it.
impl From<ResponseError> for WebhookError {
    fn from(e: ResponseError) -> Self {
        WebhookError::Request(e)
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
