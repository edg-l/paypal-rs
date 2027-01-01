//! Receives events of PayPal with axum.
//!
//! PayPal only sends to public https addresses. Put a tunnel or a reverse proxy in front of port 3000, and create the
//! webhook for its address in the developer dashboard or with `CreateWebhook`. Its id goes in PAYPAL_WEBHOOK_ID.

use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
    Router,
};
use color_eyre::Result;
use paypal_rs::{data::webhooks::EventResource, errors::WebhookError, Client, PaypalEnv};

#[derive(Clone)]
struct App {
    paypal: Client,
    webhook_id: String,
}

// Take the body as `Bytes` and not as `Json`, because the signature covers it exactly as it was sent.
async fn on_event(State(app): State<App>, headers: HeaderMap, body: Bytes) -> StatusCode {
    let event = match app.paypal.verify_webhook(&app.webhook_id, &headers, &body).await {
        Ok(event) => event,
        // PayPal sends the event again after an error, by when the signature check may work.
        Err(WebhookError::Request(error)) => {
            eprintln!("{error}");
            return StatusCode::SERVICE_UNAVAILABLE;
        }
        Err(error) => {
            eprintln!("refused a request: {error}");
            return StatusCode::BAD_REQUEST;
        }
    };

    // An event can arrive twice. Remember the ids of the handled ones in your database.
    match event.typed_resource() {
        Ok(EventResource::Capture(capture)) => {
            let related = capture.supplementary_data.and_then(|data| data.related_ids);
            let order = related.and_then(|ids| ids.order_id);
            println!("{}: order {order:?} is {:?}", event.event_type, capture.status);
        }
        Ok(EventResource::Subscription(subscription)) => {
            println!("{}: {} is {:?}", event.event_type, subscription.id, subscription.status);
        }
        _ => println!("{}: {}", event.event_type, event.resource),
    }
    StatusCode::OK
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv().ok();

    let clientid = std::env::var("PAYPAL_CLIENTID")?;
    let secret = std::env::var("PAYPAL_SECRET")?;
    let app = App {
        paypal: Client::new(clientid, secret, PaypalEnv::Sandbox),
        webhook_id: std::env::var("PAYPAL_WEBHOOK_ID")?,
    };

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, Router::new().route("/paypal", post(on_event)).with_state(app)).await?;
    Ok(())
}
