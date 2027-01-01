//! Receive events from PayPal, such as a completed payment.
//!
//! Create a webhook once, and check every request to its address with [Client::verify_webhook].
//!
//! Reference: <https://developer.paypal.com/docs/api/webhooks/v1/>

use reqwest::header::HeaderMap;

use crate::{
    data::{common::*, webhooks::*},
    endpoint::endpoint,
    errors::WebhookError,
    Client,
};

endpoint! {
    /// Creates a webhook. An app can have up to 10.
    POST "/v1/notifications/webhooks" => Webhook,
    CreateWebhook {
        body payload: WebhookPayload,
    }
}

endpoint! {
    /// Lists the webhooks of the app.
    GET "/v1/notifications/webhooks" => WebhookList,
    ListWebhooks {
    }
}

endpoint! {
    /// Shows details for a webhook, by ID.
    GET "/v1/notifications/webhooks/{}" => Webhook,
    GetWebhook {
        path webhook_id: "The id of the webhook.",
    }
}

endpoint! {
    /// Updates the `/url` or the `/event_types` of a webhook.
    PATCH "/v1/notifications/webhooks/{}" => Webhook,
    UpdateWebhook {
        path webhook_id: "The id of the webhook.",
        body operations: Vec<PatchOperation>,
    }
}

endpoint! {
    /// Deletes a webhook, by ID.
    DELETE "/v1/notifications/webhooks/{}" => (),
    DeleteWebhook {
        path webhook_id: "The id of the webhook.",
    }
}

endpoint! {
    /// Lists the kinds of events that a webhook can receive.
    GET "/v1/notifications/webhooks-event-types" => EventTypeList,
    ListEventTypes {
    }
}

endpoint! {
    /// Lists the events of the last 30 days.
    GET "/v1/notifications/webhooks-events" => WebhookEventList,
    ListWebhookEvents {
        query query: EventQuery,
    }
}

endpoint! {
    /// Shows details for an event, by ID.
    GET "/v1/notifications/webhooks-events/{}" => WebhookEvent,
    GetWebhookEvent {
        path event_id: "The id of the event.",
    }
}

endpoint! {
    /// Sends an event again.
    POST "/v1/notifications/webhooks-events/{}/resend" => WebhookEvent,
    ResendWebhookEvent {
        path event_id: "The id of the event.",
        body payload: ResendPayload,
    }
}

endpoint! {
    /// Sends an event with made-up content, to test that a webhook is reached.
    POST "/v1/notifications/simulate-event" => WebhookEvent,
    SimulateWebhookEvent {
        body payload: SimulatePayload,
    }
}

endpoint! {
    /// Checks the signature of an event. [Client::verify_webhook] is the easier way.
    POST "/v1/notifications/verify-webhook-signature" => WebhookVerification,
    VerifyWebhookSignature {
        body signature: WebhookSignature,
    }
}

impl WebhookSignature {
    /// Collects the signature from the headers and the body of the request that PayPal made.
    pub fn from_request(webhook_id: impl ToString, headers: &HeaderMap, body: &[u8]) -> Result<Self, WebhookError> {
        let header = |name: &'static str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
                .ok_or(WebhookError::MissingHeader(name))
        };

        Ok(Self {
            auth_algo: header("paypal-auth-algo")?,
            cert_url: header("paypal-cert-url")?,
            transmission_id: header("paypal-transmission-id")?,
            transmission_sig: header("paypal-transmission-sig")?,
            transmission_time: header("paypal-transmission-time")?,
            webhook_id: webhook_id.to_string(),
            webhook_event: serde_json::from_slice(body).map_err(WebhookError::InvalidBody)?,
        })
    }
}

impl Client {
    /// Returns the event of a request to your webhook, after PayPal confirmed that it sent the event.
    ///
    /// Pass the body as it was received. Parsing it and writing it again makes the signature invalid.
    /// The [HeaderMap] is the one of the `http` crate, which axum and hyper use too.
    ///
    /// Answer with a 2xx status once the event is handled. PayPal sends it again otherwise, up to 25 times in 3 days.
    ///
    /// Events of the webhook simulator fail this check, because PayPal does not support them here.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use paypal_rs::{data::webhooks::EventResource, errors::WebhookError, Client};
    /// use reqwest::header::HeaderMap;
    ///
    /// async fn on_webhook(client: &Client, headers: &HeaderMap, body: &[u8]) -> Result<(), WebhookError> {
    ///     let event = client.verify_webhook("WEBHOOK_ID", headers, body).await?;
    ///     if let Ok(EventResource::Capture(capture)) = event.typed_resource() {
    ///         println!("{}: {} is {:?}", event.event_type, capture.id, capture.status);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub async fn verify_webhook(
        &self,
        webhook_id: impl ToString,
        headers: &HeaderMap,
        body: &[u8],
    ) -> Result<WebhookEvent, WebhookError> {
        let signature = WebhookSignature::from_request(webhook_id, headers, body)?;
        let event = serde_json::from_slice(body).map_err(WebhookError::InvalidBody)?;
        let result = self.execute(&VerifyWebhookSignature::new(signature)).await?;
        match result.verification_status {
            VerificationStatus::Success => Ok(event),
            _ => Err(WebhookError::InvalidSignature),
        }
    }
}
