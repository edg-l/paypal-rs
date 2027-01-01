# Changelog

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
