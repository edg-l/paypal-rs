# Changelog

## 0.4.0

### Added

- Webhooks: `Client::verify_webhook` checks an event and `WebhookEvent::typed_resource` reads it. Endpoints to manage
  webhooks and events.
- Subscriptions, with their plans and catalog products.
- Saved payment methods: setup tokens, payment tokens, and saving a payment method during an order.
- Payouts.
- PayPal, Venmo, Apple Pay, Google Pay and local methods such as iDEAL as the payment source of an order.
  `PaypalExperienceContext` replaces `ApplicationContext`, which PayPal has deprecated.
- The order id of a capture, in `supplementary_data`, and the answer of the card issuer, in `processor_response`.
- `url` and `image_url` of an order item, and `PatchOperation::replace`.

### Changed

- The fields of `OrderPaymentSource`, `PaymentCard`, `PayerName` and `ShippingDetailName` are `Option`.
- `StoredCredential` belongs to `PaymentCard`, where PayPal expects it, and no longer to `OrderPaymentSource`.
- `PaymentSourceResponse` has `apple_pay` instead of `wallet`.
- Status enums have an `Unknown` variant. A new status of PayPal no longer makes the whole response unreadable.

### Fixed

- The debug output of a `Client` showed the access token.
- An invalid character in `HeaderParams` caused a panic. It is now `ResponseError::InvalidHeader`.

## 0.3.1

- New description, keywords and categories on crates.io. The code is the same as in 0.3.0.

## 0.3.0

### Added

- The rest of the Payments API: capture, reauthorize and void an authorization, show and refund a capture, show a refund.
- `UpdateOrder`, `RemindInvoice`, and recording and deleting invoice payments and refunds.
- `Order::approval_url`, `Order::captures`, `Order::authorizations` and `Money::new`.
- `Client::http` is public, to set a timeout or a proxy.

### Changed

- The client logs in by itself and renews its token. `get_access_token` takes `&self` and returns the `AccessToken`.
  `Auth`, `Client::auth` and `access_token_expired` are gone.
- `Authorization`, `Capture` and `Refund` are in `data::payment` and carry every field PayPal documents for them, such as
  the id. They replace `AuthorizedPaymentDetails` and `AuthorizationWithData`. Fields that PayPal may omit are `Option`.
- `AuthorizationStatus` replaces `PaymentStatus`.
- `PurchaseUnit::amount` is an `Option`, as PayPal leaves it out of some responses. So are the fields of `CardResponse` and
  `PaypalPaymentSourceResponse`.
- `SendInvoice` returns the link to the invoice.
- `PaymentDetail` replaces `RecordPaymentPayload`.
- `ResponseError` has the new variants `DecodeError` and `UnexpectedResponse`, is non-exhaustive, and boxes its `ApiError`.
- Several enums have new values and are non-exhaustive.
- `reqwest` 0.13. `jsonwebtoken` is no longer a dependency.

### Fixed

- Query parameters were appended to the url without a `?`.
- Paid invoices could not be read: payment, refund and item dates are plain dates.
- `last_updated_by` and `cancelled_by` of an invoice are strings, not dates.
- Calls that PayPal answers without a body, such as deleting an invoice, returned an error.
- Many orders could not be read, because fields that PayPal may omit were required and the `PAYER_ACTION_REQUIRED` status,
  the `JCB` card brand and other values were missing or misnamed.
- Errors without `details` or `links`, and rejected logins, were reported as decoding failures.
- The `PayPal-Auth-Assertion` header was encoded twice.
- `DisbursementMode`, `PaymentTermType::Net10` and its siblings, and `TaxIdType` were sent under names PayPal does not know.
