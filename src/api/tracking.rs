//! Tell PayPal and the buyer about shipments.
//!
//! Reference: <https://developer.paypal.com/docs/api/tracking/v1/>

use crate::data::tracking::*;
use crate::endpoint::endpoint;

endpoint! {
    /// Adds up to 20 shipments. Check the `errors` of the response, as PayPal can refuse some and accept others.
    POST "/v1/shipping/trackers-batch" => AddedTrackers,
    AddTrackers {
        body payload: TrackersPayload,
    }
}

endpoint! {
    /// Lists the shipments of a payment.
    GET "/v1/shipping/trackers" => TrackerList,
    ListTrackers {
        query query: TrackerQuery,
    }
}

endpoint! {
    /// Shows a shipment, by ID.
    GET "/v1/shipping/trackers/{}" => Tracker,
    GetTracker {
        path tracker_id: "The id of the shipment, from [Tracker::id] or [TrackerIdentifier::id].",
    }
}

endpoint! {
    /// Updates or cancels a shipment, by ID.
    PUT "/v1/shipping/trackers/{}" => (),
    UpdateTracker {
        path tracker_id: "The id of the shipment, from [Tracker::id] or [TrackerIdentifier::id].",
        body payload: TrackerPayload,
    }
}
