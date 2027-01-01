//! Use the Orders API to create, update, retrieve, authorize, and capture orders.
//!
//! Reference: <https://developer.paypal.com/docs/api/orders/v2/>

use crate::data::{common::*, orders::*};
use crate::endpoint::endpoint;

endpoint! {
    /// Creates an order. Send the buyer to its [approval page](Order::approval_url) next.
    POST "/v2/checkout/orders" => Order,
    CreateOrder {
        body payload: OrderPayload,
        idempotent request_id,
    }
}

endpoint! {
    /// Shows details for an order, by ID.
    GET "/v2/checkout/orders/{}" => Order,
    ShowOrderDetails {
        path order_id: "The order id.",
    }
}

endpoint! {
    /// Updates an order with a `CREATED` or `APPROVED` status. You cannot update an order with the `COMPLETED` status.
    PATCH "/v2/checkout/orders/{}" => (),
    UpdateOrder {
        path order_id: "The order id.",
        body operations: Vec<PatchOperation>,
    }
}

endpoint! {
    /// Captures the payment of an order, after the buyer approved it.
    POST "/v2/checkout/orders/{}/capture" => Order,
    CaptureOrder {
        path order_id: "The order id.",
        default_body payload: OrderPayment,
        idempotent request_id,
    }
}

endpoint! {
    /// Authorizes the payment of an order, after the buyer approved it. Capture the authorization later to get the money.
    POST "/v2/checkout/orders/{}/authorize" => Order,
    AuthorizeOrder {
        path order_id: "The order id.",
        default_body payload: OrderPayment,
        idempotent request_id,
    }
}

endpoint! {
    /// Adds a shipment to an order, which helps you in a dispute and lets the buyer follow it.
    POST "/v2/checkout/orders/{}/track" => Order,
    AddOrderTracker {
        path order_id: "The order id.",
        body payload: OrderTrackerPayload,
    }
}

endpoint! {
    /// Updates a shipment of an order, by ID.
    ///
    /// Replace `/status` with `CANCELLED` to cancel it.
    PATCH "/v2/checkout/orders/{}/trackers/{}" => (),
    UpdateOrderTracker {
        path order_id: "The order id.",
        path tracker_id: "The id of the shipment.",
        body operations: Vec<PatchOperation>,
    }
}

impl CaptureOrder {
    /// Pays with this instead of what the buyer approved, such as a saved payment method.
    pub fn payment_source(mut self, payment_source: PaymentSource) -> Self {
        self.payload.payment_source = Some(payment_source);
        self
    }
}

impl AuthorizeOrder {
    /// Pays with this instead of what the buyer approved, such as a saved payment method.
    pub fn payment_source(mut self, payment_source: PaymentSource) -> Self {
        self.payload.payment_source = Some(payment_source);
        self
    }
}
