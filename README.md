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
orders, payments and invoices. This is an unofficial library, not made or endorsed by PayPal.

```sh
cargo add paypal-rs
```

TLS comes from the system by default. To use rustls instead:

```sh
cargo add paypal-rs --no-default-features --features rustls
```

## Taking a payment

Create an app in the [developer dashboard](https://developer.paypal.com/dashboard/applications/sandbox) to get a client
id and a secret. Then create an order, send the buyer to its approval page, and capture the payment when they return.

```rust,no_run
use paypal_rs::{api::orders::*, data::orders::*, Client, PaypalEnv};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(
        std::env::var("PAYPAL_CLIENTID")?,
        std::env::var("PAYPAL_SECRET")?,
        PaypalEnv::Sandbox,
    );

    let payload = OrderPayloadBuilder::default()
        .intent(Intent::Capture)
        .purchase_units(vec![PurchaseUnit::new(Amount::eur("10.00"))])
        .build()?;
    let order = client.execute(&CreateOrder::new(payload)).await?;
    println!("Send the buyer to {:?}", order.approval_url());

    // After the buyer approved the order:
    let order = client.execute(&CaptureOrder::new(&order.id)).await?;
    for capture in order.captures() {
        println!("Captured {}", capture.id);
    }
    Ok(())
}
```

The client logs in by itself and renews its access token before it expires. Clones share the token. Create one client
and clone it wherever you need it.

## Errors

A call returns a `ResponseError`, which tells apart a refusal by PayPal (`ApiError`), a failed connection (`HttpError`)
and a response that could not be read (`DecodeError`, `UnexpectedResponse`).

Set `HeaderParams::request_id` and call `execute_ext` for anything that moves money. PayPal then performs the call
once, even if you retry it after a network error.

## Examples

Each one runs against the sandbox and reads `PAYPAL_CLIENTID` and `PAYPAL_SECRET` from the environment or a `.env` file.

| Command | What it does |
|---|---|
| `cargo run --example checkout` | Creates an order, waits for the approval and captures it |
| `cargo run --example refund -- CAPTURE_ID` | Refunds a captured payment, safe to retry |
| `cargo run --example invoice` | Creates an invoice and sends it |
| `cargo run --example custom_endpoint` | Calls an API that this crate does not cover |

## What is covered

| API | Covered | Missing |
|---|---|---|
| Orders v2 | create, show, update, capture, authorize | confirm payment source, tracking |
| Payments v2 | show, capture, reauthorize and void an authorization; show and refund a capture; show a refund | find eligible methods |
| Invoicing v2 | next number, create, show, list, update, delete, send, remind, cancel, record and delete payments and refunds | search, QR code, templates |

Subscriptions, webhooks, payouts, disputes, vault, catalog products and the other APIs have no types yet. You can still
call them: implement the `Endpoint` trait for a type of your own and pass it to `Client::execute`, as
[`examples/custom_endpoint.rs`](https://github.com/edg-l/paypal-rs/blob/master/examples/custom_endpoint.rs) does. Pull
requests that add such an endpoint are welcome.

## Tests

`cargo test` needs no account. It runs against a local mock server and the example responses of PayPal's OpenAPI specs.

## License

Licensed under either of [Apache License, Version 2.0](https://github.com/edg-l/paypal-rs/blob/master/LICENSE-APACHE) or
[MIT license](https://github.com/edg-l/paypal-rs/blob/master/LICENSE-MIT) at your option.
