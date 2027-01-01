//! Paypal object definitions used by the payments api.

use crate::payload::payload;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::{AuthorizationStatusDetails, Currency, LinkDescription, Money, SellerProtection};
use super::orders::{DisbursementMode, PaymentInstruction, PlatformFee};

/// The status of an authorized payment.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone, Copy)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum AuthorizationStatus {
    /// The authorized payment is created. No captured payments have been made for this authorized payment.
    Created,
    /// The authorized payment has one or more captures against it. The sum of these captured payments is greater than the amount of the original authorized payment.
    Captured,
    /// PayPal cannot authorize funds for this authorized payment.
    Denied,
    /// The authorized payment has expired.
    Expired,
    /// A captured payment was made for the authorized payment for an amount that is less than the amount of the original authorized payment.
    PartiallyCaptured,
    /// The payment which was authorized for an amount that is less than the originally requested amount.
    PartiallyCreated,
    /// The authorized payment was voided. No more captured payments can be made against this authorized payment.
    Voided,
    /// The created authorization is in pending state.
    Pending,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// An authorized payment.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone)]
pub struct Authorization {
    /// The PayPal-generated ID for the authorized payment.
    pub id: String,
    /// The status for the authorized payment.
    pub status: AuthorizationStatus,
    /// The details of the authorized order pending status.
    pub status_details: Option<AuthorizationStatusDetails>,
    /// The amount for this authorized payment.
    pub amount: Option<Money>,
    /// The API caller-provided external invoice number for this order. Appears in both the payer's transaction history and the emails that the payer receives.
    pub invoice_id: Option<String>,
    /// The API caller-provided external ID. Used to reconcile API caller-initiated transactions with PayPal transactions. Appears in transaction and settlement reports.
    pub custom_id: Option<String>,
    /// The level of protection offered as defined by PayPal Seller Protection for Merchants.
    pub seller_protection: Option<SellerProtection>,
    /// The date and time when the authorized payment expires.
    pub expiration_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The ids of the order, authorization and capture that belong to this payment.
    pub supplementary_data: Option<SupplementaryData>,
    /// The answer of the card issuer. Only for cards.
    pub processor_response: Option<ProcessorResponse>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
    /// The date and time when the transaction occurred.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time when the transaction was last updated.
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// The capture status.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum CaptureStatus {
    /// The funds for this captured payment were credited to the payee's PayPal account.
    Completed,
    ///  The funds could not be captured.
    Declined,
    /// An amount less than this captured payment's amount was partially refunded to the payer.
    PartiallyRefunded,
    /// The funds for this captured payment was not yet credited to the payee's PayPal account. For more information, see status.details.
    Pending,
    /// An amount greater than or equal to this captured payment's amount was refunded to the payer.
    Refunded,
    /// There was an error while capturing the payment.
    Failed,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Capture status reason.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum CaptureStatusDetailsReason {
    /// The payer initiated a dispute for this captured payment with PayPal.
    BuyerComplaint,
    /// The captured funds were reversed in response to the payer disputing this captured payment with
    /// the issuer of the financial instrument used to pay for this captured payment.
    Chargeback,
    /// The payer paid by an eCheck that has not yet cleared.
    Echeck,
    /// Visit your online account. In your **Account Overview**, accept and deny this payment.
    InternationalWithdrawal,
    /// No additional specific reason can be provided. For more information about this captured payment, visit your account online or contact PayPal.
    Other,
    /// The captured payment is pending manual review.
    PendingReview,
    /// The payee has not yet set up appropriate receiving preferences for their account.
    /// For more information about how to accept or deny this payment, visit your account online.
    /// This reason is typically offered in scenarios such as when the currency of the captured
    /// payment is different from the primary holding currency of the payee.
    ReceivingPreferenceMandatesManualAction,
    /// The captured funds were refunded.
    Refunded,
    /// The payer must send the funds for this captured payment. This code generally appears for manual EFTs.
    TransactionApprovedAwaitingFunding,
    /// The payee does not have a PayPal account.
    Unilateral,
    /// The payee's PayPal account is not verified.
    VerificationRequired,
    /// The risk fraud filters declined the payment.
    DeclinedByRiskFraudFilters,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Details about the captured payment status.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
pub struct CaptureStatusDetails {
    /// The reason why the captured payment status is PENDING or DENIED.
    pub reason: Option<CaptureStatusDetailsReason>,
}

/// The status of the refund
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum RefundStatus {
    /// The refund was cancelled.
    Cancelled,
    /// The refund could not be processed.
    Failed,
    /// The refund is pending. For more information, see status_details.reason.
    Pending,
    /// The funds for this transaction were debited to the customer's account.
    Completed,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Refund status reason.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum RefundStatusDetailsReason {
    /// The customer's account is funded through an eCheck, which has not yet cleared.
    Echeck,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Details about the status of the refund.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
pub struct RefundStatusDetails {
    /// The reason why the refund has the PENDING or FAILED status.
    pub reason: Option<RefundStatusDetailsReason>,
}

/// Exchange rate.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExchangeRate {
    /// The source currency from which to convert an amount.
    pub source_currency: Option<Currency>,
    /// The target currency to which to convert an amount.
    pub target_currency: Option<Currency>,
    /// The target currency amount. Equivalent to one unit of the source currency. Formatted as integer or decimal value with one to 15 digits to the right of the decimal point.
    pub value: Option<String>,
}

/// The net breakdown of the refund.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetAmountBreakdown {
    /// The converted payable amount.
    pub converted_amount: Option<Money>,
    /// The exchange rate that determines the amount that was debited from the merchant's PayPal account.
    pub exchange_rate: Option<ExchangeRate>,
    /// The net amount debited from the merchant's PayPal account.
    pub payable_amount: Option<Money>,
}

/// The breakdown of the refund.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SellerPayableBreakdown {
    /// The amount that the payee refunded to the payer.
    pub gross_amount: Option<Money>,
    /// The net amount that the payee's account is debited in the transaction currency. The net amount is calculated as gross_amount minus paypal_fee minus platform_fees.
    pub net_amount: Option<Money>,
    /// An array of breakdown values for the net amount. Returned when the currency of the refund is different from the currency of the PayPal account where the payee holds their funds.
    pub net_amount_breakdown: Option<Vec<NetAmountBreakdown>>,
    /// The net amount that the payee's account is debited in the receivable currency. Returned only in cases when the receivable currency is different from transaction currency. Example 'CNY'.
    pub net_amount_in_receivable_currency: Option<Money>,
    /// The PayPal fee that was refunded to the payer in the currency of the transaction. This fee might not match the PayPal fee that the payee paid when the payment was captured.
    pub paypal_fee: Option<Money>,
    /// The PayPal fee that was refunded to the payer in the receivable currency. Returned only in cases when the receivable currency is different from transaction currency. Example 'CNY'.
    pub paypal_fee_in_receivable_currency: Option<Money>,
    /// An array of platform or partner fees, commissions, or brokerage fees for the refund.
    pub platform_fees: Option<Vec<PlatformFee>>,
    /// The total amount refunded from the original capture to date. For example, if a payer makes a $100 purchase and was refunded $20 a week ago and was refunded $30 in this refund, the gross_amount is $30 for this refund and the total_refunded_amount is $50.
    pub total_refunded_amount: Option<Money>,
}

/// The breakdown of a captured payment.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SellerReceivableBreakdown {
    /// The amount for this captured payment in the currency of the transaction.
    pub gross_amount: Money,
    /// The applicable fee for this captured payment in the currency of the transaction.
    pub paypal_fee: Option<Money>,
    /// The applicable fee for this captured payment in the receivable currency.
    /// Returned only when the fee is charged in the receivable currency.
    pub paypal_fee_in_receivable_currency: Option<Money>,
    /// The net amount that the payee receives in their PayPal account, which is `gross_amount` minus `paypal_fee` minus `platform_fees`.
    pub net_amount: Option<Money>,
    /// The net amount that is credited to the payee's PayPal account.
    /// Returned only when the currency of the captured payment differs from the currency of that account.
    pub receivable_amount: Option<Money>,
    /// The exchange rate that determines the amount credited to the payee's PayPal account.
    pub exchange_rate: Option<ExchangeRate>,
    /// An array of platform or partner fees, commissions, or brokerage fees for the captured payment.
    pub platform_fees: Option<Vec<PlatformFee>>,
}

/// A captured payment.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Capture {
    /// The PayPal-generated ID for the captured payment.
    pub id: String,
    /// The status of the captured payment.
    pub status: CaptureStatus,
    /// The details of the captured payment status.
    pub status_details: Option<CaptureStatusDetails>,
    /// The amount for this captured payment.
    pub amount: Option<Money>,
    /// The API caller-provided external invoice number for this order. Appears in both the payer's transaction history and the emails that the payer receives.
    pub invoice_id: Option<String>,
    /// The API caller-provided external ID. Used to reconcile API caller-initiated transactions with PayPal transactions. Appears in transaction and settlement reports.
    pub custom_id: Option<String>,
    /// The level of protection offered as defined by PayPal Seller Protection for Merchants.
    pub seller_protection: Option<SellerProtection>,
    /// Indicates whether you can make additional captures against the authorized payment.
    pub final_capture: Option<bool>,
    /// The detailed breakdown of the captured payment.
    pub seller_receivable_breakdown: Option<SellerReceivableBreakdown>,
    /// The funds that are held on behalf of the merchant.
    pub disbursement_mode: Option<DisbursementMode>,
    /// The ids of the order, authorization and capture that belong to this payment.
    pub supplementary_data: Option<SupplementaryData>,
    /// The answer of the card issuer. Only for cards.
    pub processor_response: Option<ProcessorResponse>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
    /// The date and time when the transaction occurred.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time when the transaction was last updated.
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// A refund
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Refund {
    /// The PayPal-generated ID for the refund.
    pub id: String,
    /// The status of the refund.
    pub status: RefundStatus,
    /// The details of the refund status.
    pub status_details: Option<RefundStatusDetails>,
    /// The amount that the payee refunded to the payer.
    pub amount: Option<Money>,
    /// The API caller-provided external invoice number for this order. Appears in both the payer's transaction history and the emails that the payer receives.
    pub invoice_id: Option<String>,
    /// The API caller-provided external ID. Used to reconcile API caller-initiated transactions with PayPal transactions. Appears in transaction and settlement reports.
    pub custom_id: Option<String>,
    /// The reason for the refund. Appears in both the payer's transaction history and the emails that the payer receives.
    pub note_to_payer: Option<String>,
    /// The breakdown of the refund.
    pub seller_payable_breakdown: Option<SellerPayableBreakdown>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
    /// The date and time when the transaction occurred.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time when the transaction was last updated.
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
}

payload! {
    /// The options of a capture. The default captures the full authorized amount.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct CapturePayload {
        optional:
        /// The API caller-provided external invoice number for this order.
        pub invoice_id: String,
        /// An informational note about this settlement. Appears in both the payer's transaction history and the emails that the payer receives.
        pub note_to_payer: String,
        /// The amount to capture. If you omit it, the full authorized amount is captured.
        pub amount: Money,
        /// Indicates whether you can make additional captures against the authorized payment.
        /// Set to `true` if you do not intend to capture additional payments against the authorization.
        pub final_capture: bool,
        /// Any additional payment instructions for PayPal Commerce Platform customers.
        pub payment_instruction: PaymentInstruction,
        /// The payment descriptor on the payer's account statement.
        pub soft_descriptor: String,
    }
}

payload! {
    /// The options of a refund. The default refunds the full captured amount.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct RefundPayload {
        optional:
        /// The amount to refund. If you omit it, the captured amount minus previous refunds is refunded.
        pub amount: Money,
        /// The API caller-provided external ID.
        pub custom_id: String,
        /// The API caller-provided external invoice number for this order.
        pub invoice_id: String,
        /// The reason for the refund. Appears in both the payer's transaction history and the emails that the payer receives.
        pub note_to_payer: String,
        /// Any additional payment instructions for PayPal Commerce Platform customers.
        pub payment_instruction: PaymentInstruction,
    }
}

payload! {
    /// The options of a reauthorization. The default reauthorizes the original amount.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct ReauthorizePayload {
        optional:
        /// The amount to reauthorize.
        pub amount: Money,
    }
}

/// More details about a payment.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Eq, PartialEq, Clone)]
pub struct SupplementaryData {
    /// The ids of the resources that belong to the payment.
    pub related_ids: Option<RelatedIds>,
}

/// The ids of the resources that belong to a payment.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Eq, PartialEq, Clone)]
pub struct RelatedIds {
    /// The id of the order. Tells which order a webhook event about a capture is for.
    pub order_id: Option<String>,
    /// The id of the authorized payment.
    pub authorization_id: Option<String>,
    /// The id of the captured payment.
    pub capture_id: Option<String>,
}

/// The answer of a card issuer to a payment.
///
/// <https://developer.paypal.com/api/rest/sandbox/card-testing/>
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Eq, PartialEq, Clone)]
pub struct ProcessorResponse {
    /// The result, such as `0000` for an approved and `5120` for a declined payment.
    pub response_code: Option<String>,
    /// The result of the address check.
    pub avs_code: Option<String>,
    /// The result of the security code check.
    pub cvv_code: Option<String>,
    /// Whether and how to try a declined payment again.
    pub payment_advice_code: Option<String>,
}

impl RefundPayload {
    /// Refunds a part of the payment.
    pub fn partial(amount: Money) -> Self {
        Self::new().amount(amount)
    }
}

impl CapturePayload {
    /// Captures a part of the authorized amount. More can be captured later.
    pub fn partial(amount: Money) -> Self {
        Self::new().amount(amount).final_capture(false)
    }
}
