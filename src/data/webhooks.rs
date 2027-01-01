//! Paypal object definitions used by the webhooks api.

use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_with::skip_serializing_none;

use super::common::LinkDescription;
use super::invoice::Invoice;
use super::orders::Order;
use super::payment::{Authorization, Capture, Refund};
use super::products::Product;
use super::subscriptions::{Plan, Subscription};
use super::vault::PaymentToken;

/// A webhook to create.
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct WebhookPayload {
    /// The address that receives the events. Has to be https on port 443.
    pub url: String,
    /// The events to receive.
    pub event_types: Vec<EventType>,
}

impl WebhookPayload {
    /// Creates a webhook that receives the named events, such as `PAYMENT.CAPTURE.COMPLETED`. The name `*` stands for all.
    ///
    /// <https://developer.paypal.com/api/rest/webhooks/event-names/>
    pub fn new<T: ToString>(url: impl ToString, event_types: impl IntoIterator<Item = T>) -> Self {
        Self {
            url: url.to_string(),
            event_types: event_types
                .into_iter()
                .map(|name| EventType {
                    name: name.to_string(),
                    ..Default::default()
                })
                .collect(),
        }
    }
}

/// An address that receives events.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Webhook {
    /// The id of the webhook.
    pub id: String,
    /// The address.
    pub url: String,
    /// The events it receives.
    #[serde(default)]
    pub event_types: Vec<EventType>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// The webhooks of an app.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WebhookList {
    /// The webhooks.
    #[serde(default)]
    pub webhooks: Vec<Webhook>,
}

/// A kind of event.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct EventType {
    /// The name, such as `PAYMENT.CAPTURE.COMPLETED`.
    pub name: String,
    /// The description.
    pub description: Option<String>,
    /// The status, such as `ENABLED`.
    pub status: Option<String>,
    /// The versions of the resource that the event can carry.
    pub resource_versions: Option<Vec<String>>,
}

/// Kinds of events.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EventTypeList {
    /// The kinds of events.
    #[serde(default)]
    pub event_types: Vec<EventType>,
}

/// An event that PayPal sent to a webhook.
///
/// An event from the internet can be forged. Get it from [Client::verify_webhook](crate::Client::verify_webhook).
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WebhookEvent {
    /// The id. PayPal sends an event again with the same id until your server answers with a 2xx status.
    pub id: String,
    /// The name of the event, such as `PAYMENT.CAPTURE.COMPLETED`.
    pub event_type: String,
    /// The kind of the resource, such as `capture`.
    pub resource_type: Option<String>,
    /// What the event is about. Read it with [WebhookEvent::typed_resource].
    pub resource: serde_json::Value,
    /// The date and time of creation.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The version of the event.
    pub event_version: Option<String>,
    /// The version of the resource.
    pub resource_version: Option<String>,
    /// A description of the event.
    pub summary: Option<String>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl WebhookEvent {
    /// Returns what the event is about, as the type that belongs to the kind of event.
    ///
    /// Kinds that this crate has no type for are an [EventResource::Other]. One of them is `PAYMENT.SALE.COMPLETED`,
    /// a payment of a subscription. Its `billing_agreement_id` is the id of the subscription.
    pub fn typed_resource(&self) -> Result<EventResource, serde_json::Error> {
        fn read<T: serde::de::DeserializeOwned>(value: &serde_json::Value) -> Result<Box<T>, serde_json::Error> {
            T::deserialize(value).map(Box::new)
        }

        let value = &self.resource;
        let name = self.event_type.as_str();
        Ok(match self.resource_type.as_deref() {
            Some("capture") => EventResource::Capture(read(value)?),
            Some("refund") => EventResource::Refund(read(value)?),
            Some("authorization") => EventResource::Authorization(read(value)?),
            _ if name.starts_with("CHECKOUT.ORDER.") => EventResource::Order(read(value)?),
            _ if name.starts_with("BILLING.SUBSCRIPTION.") => EventResource::Subscription(read(value)?),
            _ if name.starts_with("BILLING.PLAN.") => EventResource::Plan(read(value)?),
            _ if name.starts_with("CATALOG.PRODUCT.") => EventResource::Product(read(value)?),
            _ if name.starts_with("VAULT.PAYMENT-TOKEN.") => EventResource::PaymentToken(read(value)?),
            _ if name.starts_with("INVOICING.INVOICE.") => {
                EventResource::Invoice(read(value.get("invoice").unwrap_or(value))?)
            }
            _ => EventResource::Other(value.clone()),
        })
    }
}

/// What an event is about.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum EventResource {
    /// An order.
    Order(Box<Order>),
    /// An authorized payment.
    Authorization(Box<Authorization>),
    /// A captured payment.
    Capture(Box<Capture>),
    /// A refund.
    Refund(Box<Refund>),
    /// An invoice.
    Invoice(Box<Invoice>),
    /// A product.
    Product(Box<Product>),
    /// A plan.
    Plan(Box<Plan>),
    /// A subscription.
    Subscription(Box<Subscription>),
    /// A saved payment method.
    PaymentToken(Box<PaymentToken>),
    /// Anything else, as PayPal sent it.
    Other(serde_json::Value),
}

/// Events that were sent to webhooks.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WebhookEventList {
    /// The events.
    #[serde(default)]
    pub events: Vec<WebhookEvent>,
    /// The number of events.
    pub count: Option<i64>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// Selects which events to list.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct EventQuery {
    /// The number of events to return.
    pub page_size: Option<u32>,
    /// The start of the period.
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The end of the period.
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    /// Lists only the events about this transaction.
    pub transaction_id: Option<String>,
    /// Lists only events of this kind.
    pub event_type: Option<String>,
}

/// Which webhooks to send an event to again.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct ResendPayload {
    /// The ids of the webhooks. The default is all that it was sent to before.
    pub webhook_ids: Option<Vec<String>>,
}

/// An event with made-up content to send. [Client::verify_webhook](crate::Client::verify_webhook) refuses it, because PayPal cannot verify such events.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct SimulatePayload {
    /// The name of the event.
    pub event_type: String,
    /// The webhook that receives it. Required without a url.
    #[builder(default)]
    pub webhook_id: Option<String>,
    /// The address that receives it. Required without a webhook id.
    #[builder(default)]
    pub url: Option<String>,
    /// The version of the resource.
    #[builder(default)]
    pub resource_version: Option<String>,
}

/// The signature of an event, and the event that it belongs to.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WebhookSignature {
    /// The `paypal-auth-algo` header.
    pub auth_algo: String,
    /// The `paypal-cert-url` header.
    pub cert_url: String,
    /// The `paypal-transmission-id` header.
    pub transmission_id: String,
    /// The `paypal-transmission-sig` header.
    pub transmission_sig: String,
    /// The `paypal-transmission-time` header.
    pub transmission_time: String,
    /// The id of the webhook that received the event.
    pub webhook_id: String,
    /// The body of the request, exactly as it was received. Any change of its formatting makes the signature invalid.
    pub webhook_event: Box<RawValue>,
}

/// The result of a signature check.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WebhookVerification {
    /// Whether the signature is valid.
    pub verification_status: VerificationStatus,
}

/// Whether a signature is valid.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum VerificationStatus {
    /// The signature is valid.
    Success,
    /// The signature is not valid.
    Failure,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}
