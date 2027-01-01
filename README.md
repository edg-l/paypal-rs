<p align="center">
  <img src="https://raw.githubusercontent.com/edg-l/paypal-rs/master/assets/logo.svg" alt="A crab whose shell is a coin" width="180">
</p>

# paypal-rs

[![Version](https://img.shields.io/crates/v/paypal-rs)](https://crates.io/crates/paypal-rs)
[![Downloads](https://img.shields.io/crates/d/paypal-rs)](https://crates.io/crates/paypal-rs)
[![License](https://img.shields.io/crates/l/paypal-rs)](https://crates.io/crates/paypal-rs)
[![Rust](https://github.com/edg-l/paypal-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/edg-l/paypal-rs/actions/workflows/rust.yml)
[![Docs](https://docs.rs/paypal-rs/badge.svg)](https://docs.rs/paypal-rs)

An async, strongly typed Rust client for the [PayPal REST API](https://developer.paypal.com/docs/api). It covers
orders, payments, subscriptions, saved payment methods, payouts, webhooks, invoices, disputes, shipment tracking and
transaction search. This is an unofficial library, not made or endorsed by PayPal.

```sh
cargo add paypal-rs
```

Needs Rust 1.88. TLS comes from the system by default. To use rustls instead:

```sh
cargo add paypal-rs --no-default-features --features rustls
```

## Taking a payment

Create an app in the [developer dashboard](https://developer.paypal.com/dashboard/applications/sandbox) to get a client
id and a secret. Then create an order, send the buyer to its approval page, and capture the payment when they return.

```rust,no_run
use paypal_rs::{orders::*, Client, PaypalEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(
        std::env::var("PAYPAL_CLIENTID")?,
        std::env::var("PAYPAL_SECRET")?,
        PaypalEnv::Sandbox,
    );

    let payload = OrderPayload::capture(Money::eur("10.00"))
        .paypal("https://example.com/return", "https://example.com/cancel");
    let order = client.execute(&CreateOrder::new(payload)).await?;
    println!("Send the buyer to {:?}", order.approval_url());

    // After the buyer approved the order:
    let order = client.execute(&CaptureOrder::new(&order.id).request_id("capture-42")).await?;
    for capture in order.captures() {
        println!("Captured {}", capture.id);
    }
    Ok(())
}
```

The payment source can also be a card, Venmo, Apple Pay, Google Pay, or a local method such as iDEAL or Bancontact.

## How it fits together

Each API has a module, such as `orders`, `payments` or `subscriptions`. Importing everything from it is enough to use it.

Every call is a type, such as `CreateOrder`, that you pass to `Client::execute`. What you send is a payload: `new` takes
the fields that PayPal requires, and a method for each other field adds to it.

```rust
use paypal_rs::orders::*;

let mug = PurchaseUnit::new(Money::eur("10.00"))
    .description("A mug")
    .invoice_id("2024-0042");
let payload = OrderPayload::new(Intent::Capture, [mug]);
```

`Client::fetch_all` returns the items of every page of a list, such as all plans with `ListPlans::new()`.

The client logs in by itself and renews its access token before it expires. Clones share the token. Create one client
and clone it wherever you need it.

## Receiving webhooks

A buyer can pay and close the tab before they return to your site. PayPal tells your server through a webhook.
`Client::verify_webhook` asks PayPal whether the event is genuine, and returns it with a typed resource:

```rust,no_run
use paypal_rs::{webhooks::*, Client};
use reqwest::header::HeaderMap;

async fn on_event(client: &Client, headers: &HeaderMap, body: &[u8]) -> Result<(), WebhookError> {
    let event = client.verify_webhook("WEBHOOK_ID", headers, body).await?;
    if let Ok(EventResource::Capture(capture)) = event.typed_resource() {
        println!("{} is {:?}", capture.id, capture.status);
    }
    Ok(())
}
```

With the feature `local-verify`, `Client::verify_webhook_locally` checks the signature itself. It asks PayPal only once,
for the certificate.

Pass the body exactly as it arrived. The `webhook` example is a complete server with axum.

## Errors and retries

`ResponseError::issue` returns PayPal's code for what went wrong:

```rust,no_run
use paypal_rs::{orders::*, Client};

async fn capture(client: &Client, order_id: &str) {
    let capture = CaptureOrder::new(order_id).request_id(format!("capture-{order_id}"));
    match client.execute(&capture).await {
        Ok(order) => println!("{:?}", order.status),
        Err(error) if error.issue() == Some("INSTRUMENT_DECLINED") => println!("Ask for another card"),
        Err(error) => println!("{error}"),
    }
}
```

Give every call that moves money a `request_id`. PayPal performs calls with the same id once, and the client then
repeats the call by itself after a network or server error. It also repeats calls that only read. Calls that PayPal
offers no such protection for have no `request_id` method and are never repeated. `Client::max_retries` sets the limit.

## Examples

Each one runs against the sandbox and reads `PAYPAL_CLIENTID` and `PAYPAL_SECRET` from the environment or a `.env` file.

| Command | What it does |
|---|---|
| `cargo run --example checkout` | Creates an order, waits for the approval and captures it |
| `cargo run --example refund -- CAPTURE_ID` | Refunds a captured payment, safe to retry |
| `cargo run --example webhook` | Receives events with axum |
| `cargo run --example subscription` | Creates a product, a monthly plan and a subscription |
| `cargo run --example invoice` | Creates an invoice and sends it |
| `cargo run --example balance` | Shows the balances and the transactions of the last 30 days |
| `cargo run --example custom_endpoint` | Calls an API that this crate does not cover |

## What is covered

| API | Covered | Missing |
|---|---|---|
| Orders v2 | create, show, update, capture, authorize, track | confirm payment source |
| Payments v2 | show, capture, reauthorize and void an authorization; show and refund a capture; show a refund | find eligible methods |
| Subscriptions v1 | products, plans and subscriptions: everything | |
| Payment method tokens v3 | setup tokens and payment tokens: everything | |
| Payouts v1 | everything | |
| Webhooks v1 | webhooks, event types, events, resend, simulate, verify | lookups |
| Invoicing v2 | invoices, payments, refunds, search, QR codes and templates: everything | |
| Disputes v1 | list, show, evidence, appeal, accept, message, offers, returns, escalate | file uploads, which PayPal does not document |
| Shipment tracking v1 | add, list, show, update | |
| Transaction search v1 | transactions and balances: everything | |

Partner referrals are for marketplaces that PayPal approved, and are not covered until someone needs them. You can call
them and anything else today: implement the `Endpoint` trait for a type of your own and pass it to `Client::execute`, as
[`examples/custom_endpoint.rs`](https://github.com/edg-l/paypal-rs/blob/master/examples/custom_endpoint.rs) does. Pull
requests that add an endpoint are welcome.

## Tests

`cargo test` needs no account. It runs against a local mock server, and compares the types with samples made from
PayPal's OpenAPI specs. `scripts/spec_samples.py` updates those samples.

`cargo test --test sandbox -- --ignored` calls the real sandbox. It needs `PAYPAL_CLIENTID` and `PAYPAL_SECRET`.

## License

Licensed under either of [Apache License, Version 2.0](https://github.com/edg-l/paypal-rs/blob/master/LICENSE-APACHE) or
[MIT license](https://github.com/edg-l/paypal-rs/blob/master/LICENSE-MIT) at your option.
