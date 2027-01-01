//! Send money to many receivers at once.
//!
//! Reference: <https://developer.paypal.com/docs/api/payments.payouts-batch/v1/>

use crate::data::{common::PageQuery, payouts::*};
use crate::endpoint::{endpoint, paged};

endpoint! {
    /// Sends a payout. PayPal processes it in the background.
    POST "/v1/payments/payouts" => Payout,
    CreatePayout {
        body payload: PayoutPayload,
        idempotent request_id,
    }
}

endpoint! {
    /// Shows the status of a payout and a page of its payments, by ID.
    GET "/v1/payments/payouts/{}" => PayoutBatch,
    GetPayout {
        path payout_batch_id: "The id of the payout.",
        default_query query: PageQuery,
    }
}

paged!(GetPayout, PayoutItem, items);

endpoint! {
    /// Shows details for a payment of a payout, by ID.
    GET "/v1/payments/payouts-item/{}" => PayoutItem,
    GetPayoutItem {
        path payout_item_id: "The id of the payment.",
    }
}

endpoint! {
    /// Cancels an unclaimed payment of a payout, which returns the money.
    POST "/v1/payments/payouts-item/{}/cancel" => PayoutItem,
    CancelPayoutItem {
        path payout_item_id: "The id of the payment.",
    }
}
