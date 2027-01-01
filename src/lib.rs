#![doc = include_str!("../README.md")]
#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod api;
pub mod client;
pub mod countries;
mod data;
pub mod endpoint;
pub mod errors;
mod payload;
pub use client::*;
pub use endpoint::Endpoint;
pub use errors::{PaypalError, ResponseError, WebhookError};
pub use payload::IntoField;

pub mod common {
    //! The types that several apis share. The module of each api has them too.

    pub use crate::data::common::*;
}

pub mod orders {
    //! Take payments.
    //!
    //! Create an order, send the buyer to its approval page, and capture it when they return.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::orders::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::orders::*;
    #[doc(no_inline)]
    pub use crate::payments::{Authorization, AuthorizationStatus, Capture, CaptureStatus, Refund, RefundStatus};
}

pub mod payments {
    //! Capture and void authorized payments, and refund captured ones.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::payments::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::payment::*;
}

pub mod subscriptions {
    //! Take regular payments.
    //!
    //! Create a product and a plan once. Then create a subscription for each buyer, and send them to its approval page.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::products::*;
    pub use crate::api::subscriptions::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::products::*;
    pub use crate::data::subscriptions::*;
    #[doc(no_inline)]
    pub use crate::orders::{PayerName, PaymentMethod, Phone, ShippingDetail, ShippingPreference};
}

pub mod vault {
    //! Save payment methods for later payments.
    //!
    //! To save one without a payment, create a setup token, have the buyer approve it, and create a payment token from it.
    //! To save one during a payment, set the `attributes` of the payment source of an order.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::vault::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::vault::*;
    #[doc(no_inline)]
    pub use crate::orders::{CustomerType, PaymentCard, UsagePattern, UsageType, VaultCustomer, VerificationMethod};
}

pub mod payouts {
    //! Send money to many receivers at once.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::payouts::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::payouts::*;
}

pub mod webhooks {
    //! Receive events from PayPal, such as a completed payment.
    //!
    //! Create a webhook once, and check every request to its address with [Client::verify_webhook](crate::Client::verify_webhook).

    #[doc(no_inline)]
    pub use crate::Endpoint;
    #[doc(no_inline)]
    pub use crate::WebhookError;
    pub use crate::api::webhooks::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::webhooks::*;
}

pub mod invoices {
    //! Create, send and manage invoices.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::invoice::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::invoice::*;
    #[doc(no_inline)]
    pub use crate::orders::InvoiceNumber;
}

pub mod disputes {
    //! Respond to the complaints of buyers.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::disputes::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::disputes::*;
}

pub mod reports {
    //! Search the transactions of your account, and read its balances.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::reports::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::reports::*;
}

pub mod tracking {
    //! Tell PayPal and the buyer about shipments.
    //!
    //! For a payment of an order, [AddOrderTracker](crate::orders::AddOrderTracker) does the same.

    #[doc(no_inline)]
    pub use crate::Endpoint;
    pub use crate::api::tracking::*;
    #[doc(no_inline)]
    pub use crate::common::*;
    pub use crate::data::tracking::*;
}

/// The paypal api endpoint used on a live application.
pub const LIVE_ENDPOINT: &str = "https://api-m.paypal.com";
/// The paypal api endpoint used on when testing.
pub const SANDBOX_ENDPOINT: &str = "https://api-m.sandbox.paypal.com";
/// Represents the optional header values used on paypal requests.
///
/// <https://developer.paypal.com/docs/api/reference/api-requests/#paypal-auth-assertion>
#[derive(Debug, Default, Clone)]
pub struct HeaderParams {
    /// The merchant payer id used on PayPal-Auth-Assertion
    pub merchant_payer_id: Option<String>,
    /// Verifies that the payment originates from a valid, user-consented device and application.
    /// Reduces fraud and decreases declines. Transactions that do not include a client metadata ID are not eligible for PayPal Seller Protection.
    pub client_metadata_id: Option<String>,
    /// Identifies the caller as a PayPal partner. To receive revenue attribution, specify a unique build notation (BN) code.
    /// BN codes provide tracking on all transactions that originate or are associated with a particular partner.
    pub partner_attribution_id: Option<String>,
    /// The media type. Defaults to `application/json`.
    pub content_type: Option<String>,
}

#[cfg(test)]
mod tests {
    use crate::common::Currency;
    use crate::countries::Country;
    use crate::{Client, PaypalEnv};
    use std::str::FromStr;

    #[test]
    fn debug_output_hides_the_secret() {
        let client = Client::new("id".to_string(), "hunter2".to_string(), PaypalEnv::Sandbox);
        assert!(!format!("{client:?}").contains("hunter2"));
    }

    #[test]
    fn test_currency() {
        assert_eq!(Currency::EUR.to_string(), "EUR");
        assert_eq!(Currency::JPY.to_string(), "JPY");
        assert_eq!(Currency::JPY, Currency::from_str("JPY").unwrap());
    }

    #[test]
    fn test_country() {
        assert_eq!(Country::US.to_string(), "US");
        assert_eq!(Country::ES.to_string(), "ES");
        assert_eq!(Country::ES, Country::from_str("ES").unwrap());
    }
}
