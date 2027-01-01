//! Send money to many receivers at once.
//!
//! Reference: <https://developer.paypal.com/docs/api/payments.payouts-batch/v1/>

use crate::{
    data::{common::PageQuery, payouts::*},
    endpoint::endpoint,
};

endpoint! {
    /// Sends a payout. PayPal processes it in the background.
    ///
    /// Set [SenderBatchHeader::sender_batch_id] to be able to retry it without paying twice.
    POST "/v1/payments/payouts" => Payout,
    CreatePayout {
        body payload: PayoutPayload,
    }
}

endpoint! {
    /// Shows the status of a payout and a page of its payments, by ID.
    GET "/v1/payments/payouts/{}" => PayoutBatch,
    GetPayout {
        path payout_batch_id: "The id of the payout.",
        query query: PageQuery,
    }
}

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
