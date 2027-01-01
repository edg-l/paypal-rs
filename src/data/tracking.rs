//! Paypal object definitions used by the shipment tracking api.

use crate::errors::PaypalError;
use crate::payload::payload;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::LinkDescription;

payload! {
    /// The shipment of a payment.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TrackerPayload {
        /// The id of the captured payment.
        pub transaction_id: String,
        /// The status of the shipment.
        pub status: TrackingStatus,
        optional:
        /// The tracking number.
        pub tracking_number: String,
        /// The [carrier](https://developer.paypal.com/docs/tracking/reference/carriers/), such as `ES_CORREOS` or `OTHER`.
        pub carrier: String,
        /// The name of the carrier, if the carrier is `OTHER`.
        pub carrier_name_other: String,
        /// The date of the shipment.
        pub shipment_date: chrono::NaiveDate,
        /// Whether PayPal sends the buyer an email.
        pub notify_buyer: bool,
        /// The number of shipped items.
        pub quantity: u32,
    }
}

payload! {
    /// The shipments to add.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TrackersPayload {
        /// The shipments, up to 20.
        pub trackers: Vec<TrackerPayload>,
    }
}

/// The shipment of a payment.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Tracker {
    /// The id of the captured payment.
    pub transaction_id: String,
    /// The status of the shipment.
    pub status: TrackingStatus,
    /// The tracking number.
    pub tracking_number: Option<String>,
    /// The carrier.
    pub carrier: Option<String>,
    /// The name of the carrier, if the carrier is `OTHER`.
    pub carrier_name_other: Option<String>,
    /// The date of the shipment.
    pub shipment_date: Option<chrono::NaiveDate>,
    /// Whether PayPal sent the buyer an email.
    pub notify_buyer: Option<bool>,
    /// The number of shipped items.
    pub quantity: Option<u32>,
    /// The page where the buyer can follow the shipment.
    pub tracking_url: Option<String>,
    /// The time of the last change. PayPal documents a date, and sends the milliseconds since 1970.
    pub last_updated_time: Option<String>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// A shipment that was added.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TrackerIdentifier {
    /// The id of the captured payment.
    pub transaction_id: String,
    /// The tracking number.
    pub tracking_number: Option<String>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl Tracker {
    /// Returns the id of the shipment, which [GetTracker](crate::tracking::GetTracker) takes.
    pub fn id(&self) -> String {
        tracker_id(&self.transaction_id, self.tracking_number.as_deref())
    }
}

impl TrackerIdentifier {
    /// Returns the id of the shipment, which [GetTracker](crate::tracking::GetTracker) takes.
    pub fn id(&self) -> String {
        tracker_id(&self.transaction_id, self.tracking_number.as_deref())
    }
}

fn tracker_id(transaction_id: &str, tracking_number: Option<&str>) -> String {
    format!("{transaction_id}-{}", tracking_number.unwrap_or("NOTRACKER"))
}

/// The shipments that were added, and the ones that were refused.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct AddedTrackers {
    /// The shipments that were added.
    #[serde(default)]
    pub tracker_identifiers: Vec<TrackerIdentifier>,
    /// Why shipments were refused.
    #[serde(default)]
    pub errors: Vec<PaypalError>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// The shipments of a payment.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TrackerList {
    /// The shipments.
    #[serde(default)]
    pub trackers: Vec<Tracker>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

payload! {
    /// Selects the shipments to list.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TrackerQuery {
        /// The id of the captured payment.
        pub transaction_id: String,
        optional:
        /// The tracking number.
        pub tracking_number: String,
    }
}

/// The status of a shipment.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum TrackingStatus {
    /// The items are on their way.
    Shipped,
    /// The items arrived.
    Delivered,
    /// The shipment is on hold.
    OnHold,
    /// The shipment is cancelled.
    Cancelled,
    /// The buyer picks the items up.
    LocalPickup,
    /// The shipment was created.
    ShipmentCreated,
    /// The carrier has the items.
    DroppedOff,
    /// The items are on their way.
    InTransit,
    /// The items were returned.
    Returned,
    /// The label was printed.
    LabelPrinted,
    /// There was an error.
    Error,
    /// The shipment is not confirmed.
    Unconfirmed,
    /// The pickup failed.
    PickupFailed,
    /// The delivery is delayed.
    DeliveryDelayed,
    /// The delivery is scheduled.
    DeliveryScheduled,
    /// The delivery failed.
    DeliveryFailed,
    /// The items are on their way back.
    Inreturn,
    /// The shipment is being processed.
    InProcess,
    /// The shipment is new.
    New,
    /// The shipment is void.
    Void,
    /// The shipment was processed.
    Processed,
    /// The items were not shipped.
    NotShipped,
    /// The shipment is complete.
    Completed,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}
