# Changelog

## 0.6.0

### Added

- Disputes: list, show, and respond with evidence, messages and offers.
- Transaction search and balances, in `reports`.
- Shipment tracking, in `tracking` for any payment and with `AddOrderTracker` for an order.
- Invoice search, templates and QR codes.
- `Client::verify_webhook_locally`, which checks a webhook without asking PayPal each time. Needs the feature
  `local-verify`.
- `Endpoint::read`, for endpoints of your own whose response is not json.

### Changed

- The crate uses the 2024 edition and needs Rust 1.88.
- `PagedEndpoint` has `first_page` and `next_page`, to support lists whose pages have a token instead of a number.
- `QrCodeParams` replaces `QRCodeParams`, and the constants `QR_ACTION_PAY` and `QR_ACTION_DETAILS` are gone.

### Fixed

- PayPal refused dates in queries such as `EventQuery`, because they had nanoseconds.

## 0.5.1

### Security

- Ids are escaped in the url of a request. Before, an id that came from a user, such as the order id in the address a buyer
  returns to, could contain `../` or `?` and send the request to a different endpoint of PayPal, with your credentials.
  Every earlier version is affected.

### Added

- `endpoint::path_segment`, to escape ids in endpoints of your own.

## 0.5.0

### Added

- `RecipientInfo::from_email`, and the address of an `InvoicerInfo`.

### Changed

- `business_name` of `BillingInfo` and `ContactInformation` is an `Option`, as PayPal leaves it out.
- The amount of an invoice `Discount` is a `Money`.

### Fixed

- Deleting, reminding of and cancelling an invoice returned an error although they had succeeded, because PayPal sends
  a response body that it does not document.
- The recipients of an invoice were not sent. `InvoicePayload::primary_recipients` replaces the misnamed
  `primary_recipient`.
- Invoices for a recipient without a business name could not be read.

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

- Shortcuts for common payloads, such as `OrderPayload::capture`, `BillingCycle::monthly` and `RefundPayload::partial`.
- `request_id` on every call that PayPal can protect from being performed twice. The client repeats those calls and the ones
  that only read after a network or server error, up to `Client::max_retries` times.
- `Client::fetch_all` returns the items of all pages of a list.
- `issue` of `ResponseError` and `PaypalError`, and a readable message for both.

### Changed

- Each api has one module with everything it needs. `paypal_rs::orders` replaces `api::orders` and `data::orders`, and
  the others follow: `payments`, `invoices` and `common`.
- The `...Builder` types are gone. `OrderPayload::new(..).payer(..)` replaces `OrderPayloadBuilder::default()..build()?`.
  A missing required field is now a compile error.
- Optional payloads and queries are not part of `new`, as in `SendInvoice::new(id).payload(..)`.
- `request_id` of a call replaces `HeaderParams::request_id`. `PageQuery` replaces `Query`.
- `PaymentSource` is the payment source of an order, for creating and for capturing it. `OrderPayment` replaces
  `PaymentSourceBody`.
- `PaypalError::details` is a list of `ErrorDetail`.
- The fields of `PaymentCard`, `PayerName` and `ShippingDetailName` are `Option`.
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
