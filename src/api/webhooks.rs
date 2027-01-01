//! Receive events from PayPal, such as a completed payment.
//!
//! Reference: <https://developer.paypal.com/docs/api/webhooks/v1/>

use reqwest::header::HeaderMap;

use crate::endpoint::endpoint;
use crate::{
    Client,
    data::{common::*, webhooks::*},
    errors::WebhookError,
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
        default_query query: EventQuery,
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
        default_body payload: ResendPayload,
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
    /// use paypal_rs::{webhooks::*, Client};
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
    /// Returns the event of a request to your webhook, after checking its signature with the certificate of PayPal.
    ///
    /// Does the same as [Client::verify_webhook] without a request to PayPal for each event. Only the certificate is
    /// downloaded, once. Needs the feature `local-verify`.
    ///
    /// Can check the events of the webhook simulator too. Their webhook id is `WEBHOOK_ID`.
    #[cfg(feature = "local-verify")]
    pub async fn verify_webhook_locally(
        &self,
        webhook_id: impl ToString,
        headers: &HeaderMap,
        body: &[u8],
    ) -> Result<WebhookEvent, WebhookError> {
        let signature = WebhookSignature::from_request(webhook_id, headers, body)?;
        let event = serde_json::from_slice(body).map_err(WebhookError::InvalidBody)?;
        let certificate = self
            .signing_certificate(&signature.cert_url)
            .await?
            .ok_or(WebhookError::InvalidSignature)?;
        if signature.is_signed_by(&certificate, body) {
            Ok(event)
        } else {
            Err(WebhookError::InvalidSignature)
        }
    }
}

#[cfg(feature = "local-verify")]
impl WebhookSignature {
    /// Returns whether the key of a certificate in the pem format made this signature.
    ///
    /// <https://developer.paypal.com/api/rest/webhooks/rest/#self-verification-method>
    fn is_signed_by(&self, certificate: &[u8], body: &[u8]) -> bool {
        use base64::{Engine, engine::general_purpose::STANDARD};
        use ring::signature::{RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};

        let Ok(signature) = STANDARD.decode(&self.transmission_sig) else {
            return false;
        };
        let Ok((_, pem)) = x509_parser::pem::parse_x509_pem(certificate) else {
            return false;
        };
        let Ok(certificate) = pem.parse_x509() else {
            return false;
        };
        let message = format!(
            "{}|{}|{}|{}",
            self.transmission_id,
            self.transmission_time,
            self.webhook_id,
            crc32fast::hash(body)
        );
        let key = &certificate.public_key().subject_public_key.data;
        self.auth_algo == "SHA256withRSA"
            && certificate.validity().is_valid()
            && UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, key)
                .verify(message.as_bytes(), &signature)
                .is_ok()
    }
}
