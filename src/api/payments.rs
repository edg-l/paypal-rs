//! Call the Payments API to authorize payments, capture authorized payments, refund payments that have already been captured, and show payment information.
//!
//! Reference: <https://developer.paypal.com/docs/api/payments/v2/>

use std::borrow::Cow;

use crate::{data::payment::*, endpoint::Endpoint};

/// Shows details for an authorized payment, by ID.
#[derive(Debug, Clone)]
pub struct GetAuthorizedPayment {
    /// The ID of the authorized payment.
    pub authorization_id: String,
}

impl GetAuthorizedPayment {
    /// New constructor.
    pub fn new(authorization_id: impl ToString) -> Self {
        Self {
            authorization_id: authorization_id.to_string(),
        }
    }
}

impl Endpoint for GetAuthorizedPayment {
    type Query = ();

    type Body = ();

    type Response = Authorization;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Owned(format!("/v2/payments/authorizations/{}", self.authorization_id))
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::GET
    }
}

/// Captures an authorized payment, by ID.
#[derive(Debug, Clone)]
pub struct CaptureAuthorizedPayment {
    /// The ID of the authorized payment.
    pub authorization_id: String,
    /// The payload.
    pub payload: CapturePayload,
}

impl CaptureAuthorizedPayment {
    /// New constructor.
    pub fn new(authorization_id: impl ToString, payload: CapturePayload) -> Self {
        Self {
            authorization_id: authorization_id.to_string(),
            payload,
        }
    }
}

impl Endpoint for CaptureAuthorizedPayment {
    type Query = ();

    type Body = CapturePayload;

    type Response = Capture;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Owned(format!("/v2/payments/authorizations/{}/capture", self.authorization_id))
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::POST
    }

    fn body(&self) -> Option<Self::Body> {
        Some(self.payload.clone())
    }
}

/// Reauthorizes an authorized PayPal account payment, by ID.
///
/// To ensure that funds are still available, reauthorize a payment after its initial three-day honor period expires.
#[derive(Debug, Clone)]
pub struct ReauthorizePayment {
    /// The ID of the authorized payment.
    pub authorization_id: String,
    /// The payload.
    pub payload: ReauthorizePayload,
}

impl ReauthorizePayment {
    /// New constructor.
    pub fn new(authorization_id: impl ToString, payload: ReauthorizePayload) -> Self {
        Self {
            authorization_id: authorization_id.to_string(),
            payload,
        }
    }
}

impl Endpoint for ReauthorizePayment {
    type Query = ();

    type Body = ReauthorizePayload;

    type Response = Authorization;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Owned(format!(
            "/v2/payments/authorizations/{}/reauthorize",
            self.authorization_id
        ))
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::POST
    }

    fn body(&self) -> Option<Self::Body> {
        Some(self.payload.clone())
    }
}

/// Voids, or cancels, an authorized payment, by ID. You cannot void an authorized payment that has been fully captured.
///
/// The response is `None` when PayPal answers without a body.
#[derive(Debug, Clone)]
pub struct VoidAuthorizedPayment {
    /// The ID of the authorized payment.
    pub authorization_id: String,
}

impl VoidAuthorizedPayment {
    /// New constructor.
    pub fn new(authorization_id: impl ToString) -> Self {
        Self {
            authorization_id: authorization_id.to_string(),
        }
    }
}

impl Endpoint for VoidAuthorizedPayment {
    type Query = ();

    type Body = ();

    type Response = Option<Authorization>;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Owned(format!("/v2/payments/authorizations/{}/void", self.authorization_id))
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::POST
    }
}

/// Shows details for a captured payment, by ID.
#[derive(Debug, Clone)]
pub struct GetCapturedPayment {
    /// The ID of the captured payment.
    pub capture_id: String,
}

impl GetCapturedPayment {
    /// New constructor.
    pub fn new(capture_id: impl ToString) -> Self {
        Self {
            capture_id: capture_id.to_string(),
        }
    }
}

impl Endpoint for GetCapturedPayment {
    type Query = ();

    type Body = ();

    type Response = Capture;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Owned(format!("/v2/payments/captures/{}", self.capture_id))
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::GET
    }
}

/// Refunds a captured payment, by ID.
///
/// Set [HeaderParams::request_id](crate::HeaderParams::request_id) to be able to retry a refund without making it twice.
#[derive(Debug, Clone)]
pub struct RefundCapturedPayment {
    /// The ID of the captured payment.
    pub capture_id: String,
    /// The payload.
    pub payload: RefundPayload,
}

impl RefundCapturedPayment {
    /// New constructor.
    pub fn new(capture_id: impl ToString, payload: RefundPayload) -> Self {
        Self {
            capture_id: capture_id.to_string(),
            payload,
        }
    }
}

impl Endpoint for RefundCapturedPayment {
    type Query = ();

    type Body = RefundPayload;

    type Response = Refund;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Owned(format!("/v2/payments/captures/{}/refund", self.capture_id))
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::POST
    }

    fn body(&self) -> Option<Self::Body> {
        Some(self.payload.clone())
    }
}

/// Shows details for a refund, by ID.
#[derive(Debug, Clone)]
pub struct GetRefund {
    /// The ID of the refund.
    pub refund_id: String,
}

impl GetRefund {
    /// New constructor.
    pub fn new(refund_id: impl ToString) -> Self {
        Self {
            refund_id: refund_id.to_string(),
        }
    }
}

impl Endpoint for GetRefund {
    type Query = ();

    type Body = ();

    type Response = Refund;

    fn relative_path(&self) -> Cow<'_, str> {
        Cow::Owned(format!("/v2/payments/refunds/{}", self.refund_id))
    }

    fn method(&self) -> reqwest::Method {
        reqwest::Method::GET
    }
}
