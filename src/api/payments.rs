//! Call the Payments API to authorize payments, capture authorized payments, refund payments that have already been captured, and show payment information.
//!
//! Reference: <https://developer.paypal.com/docs/api/payments/v2/>

use crate::{data::payment::*, endpoint::endpoint};

endpoint! {
    /// Shows details for an authorized payment, by ID.
    GET "/v2/payments/authorizations/{}" => Authorization,
    GetAuthorizedPayment {
        path authorization_id: "The ID of the authorized payment.",
    }
}

endpoint! {
    /// Captures an authorized payment, by ID.
    ///
    /// Set [HeaderParams::request_id](crate::HeaderParams::request_id) to be able to retry it without capturing it twice.
    POST "/v2/payments/authorizations/{}/capture" => Capture,
    CaptureAuthorizedPayment {
        path authorization_id: "The ID of the authorized payment.",
        body payload: CapturePayload,
    }
}

endpoint! {
    /// Reauthorizes an authorized PayPal account payment, by ID.
    ///
    /// To ensure that funds are still available, reauthorize a payment after its initial three-day honor period expires.
    POST "/v2/payments/authorizations/{}/reauthorize" => Authorization,
    ReauthorizePayment {
        path authorization_id: "The ID of the authorized payment.",
        body payload: ReauthorizePayload,
    }
}

endpoint! {
    /// Voids, or cancels, an authorized payment, by ID. You cannot void an authorized payment that has been fully captured.
    ///
    /// The response is `None` when PayPal answers without a body.
    POST "/v2/payments/authorizations/{}/void" => Option<Authorization>,
    VoidAuthorizedPayment {
        path authorization_id: "The ID of the authorized payment.",
    }
}

endpoint! {
    /// Shows details for a captured payment, by ID.
    GET "/v2/payments/captures/{}" => Capture,
    GetCapturedPayment {
        path capture_id: "The ID of the captured payment.",
    }
}

endpoint! {
    /// Refunds a captured payment, by ID.
    ///
    /// Set [HeaderParams::request_id](crate::HeaderParams::request_id) to be able to retry it without refunding it twice.
    POST "/v2/payments/captures/{}/refund" => Refund,
    RefundCapturedPayment {
        path capture_id: "The ID of the captured payment.",
        body payload: RefundPayload,
    }
}

endpoint! {
    /// Shows details for a refund, by ID.
    GET "/v2/payments/refunds/{}" => Refund,
    GetRefund {
        path refund_id: "The ID of the refund.",
    }
}
