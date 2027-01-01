//! Paypal object definitions used by the payouts api.

use crate::payload::{IntoField, payload};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::{Currency, LinkDescription, Money};
use crate::errors::PaypalError;

payload! {
    /// Payments to send to up to 15,000 recipients.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PayoutPayload {
        /// What the payments have in common.
        pub sender_batch_header: SenderBatchHeader,
        /// The payments.
        pub items: Vec<PayoutItemPayload>,
    }
}

payload! {
    /// What the payments of a payout have in common.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct SenderBatchHeader {
        optional:
        /// Your own id of the payout. PayPal refuses an id that was used in the last 30 days, which prevents paying twice.
        pub sender_batch_id: String,
        /// How the receivers are identified.
        pub recipient_type: RecipientType,
        /// The subject of the email to the receivers.
        pub email_subject: String,
        /// The text of the email to the receivers.
        pub email_message: String,
    }
}

payload! {
    /// A payment to one receiver.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PayoutItemPayload {
        /// The receiver, identified as the recipient type says.
        pub receiver: String,
        /// The amount.
        pub amount: PayoutAmount,
        optional:
        /// How the receiver is identified.
        pub recipient_type: RecipientType,
        /// Your own id of the payment.
        pub sender_item_id: String,
        /// A note to the receiver.
        pub note: String,
        /// The wallet that receives the payment. The default is PayPal.
        pub recipient_wallet: RecipientWallet,
        /// The language of the email, such as `es-ES`.
        pub notification_language: String,
        /// The purpose of the payment.
        pub purpose: PayoutPurpose,
    }
}

payload! {
    /// An amount of money, as the payouts api writes it.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PayoutAmount {
        /// The currency.
        pub currency: Currency,
        /// The value.
        pub value: String,
    }
}

/// How a receiver is identified.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum RecipientType {
    /// An email address.
    Email,
    /// A phone number.
    Phone,
    /// The id of a PayPal account.
    PaypalId,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The wallet that receives a payment.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum RecipientWallet {
    /// PayPal.
    Paypal,
    /// Venmo.
    Venmo,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The purpose of a payment.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PayoutPurpose {
    /// Awards.
    Awards,
    /// Prizes.
    Prizes,
    /// Donations.
    Donations,
    /// Goods.
    Goods,
    /// Services.
    Services,
    /// Rebates.
    Rebates,
    /// Cashback.
    Cashback,
    /// Discounts.
    Discounts,
    /// Anything but goods or services.
    NonGoodsOrServices,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// A payout that was just created.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Payout {
    /// The status and totals.
    pub batch_header: PayoutBatchHeader,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// A page of the payments of a payout.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PayoutBatch {
    /// The status and totals.
    pub batch_header: PayoutBatchHeader,
    /// The payments.
    #[serde(default)]
    pub items: Vec<PayoutItem>,
    /// The total number of items. Returned only when the query asks for it.
    pub total_items: Option<i64>,
    /// The total number of pages. Returned only when the query asks for it.
    pub total_pages: Option<i64>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// The status and totals of a payout.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PayoutBatchHeader {
    /// The id of the payout.
    pub payout_batch_id: String,
    /// The status.
    pub batch_status: PayoutBatchStatus,
    /// The date and time of creation.
    pub time_created: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time of completion.
    pub time_completed: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time at which the payout was closed.
    pub time_closed: Option<chrono::DateTime<chrono::Utc>>,
    /// What the payments have in common.
    pub sender_batch_header: Option<SenderBatchHeader>,
    /// The total of the payments.
    pub amount: Option<PayoutAmount>,
    /// The total of the fees.
    pub fees: Option<PayoutAmount>,
}

/// The status of a payout.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PayoutBatchStatus {
    /// PayPal denied the payout.
    Denied,
    /// The payout waits to be processed.
    Pending,
    /// The payout is being processed.
    Processing,
    /// The payout was processed. Single payments may still be unclaimed or have failed.
    Success,
    /// The payout was cancelled.
    Canceled,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// A payment of a payout.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PayoutItem {
    /// The id of the payment.
    pub payout_item_id: String,
    /// The id of the payout.
    pub payout_batch_id: String,
    /// The id of the transaction.
    pub transaction_id: Option<String>,
    /// The id of the activity.
    pub activity_id: Option<String>,
    /// The status.
    pub transaction_status: Option<PayoutItemStatus>,
    /// The fee.
    pub payout_item_fee: Option<PayoutAmount>,
    /// Your own id of the payout.
    pub sender_batch_id: Option<String>,
    /// The receiver and the amount.
    pub payout_item: PayoutItemDetail,
    /// The currency conversion.
    pub currency_conversion: Option<PayoutConversion>,
    /// The date and time of the last change.
    pub time_processed: Option<chrono::DateTime<chrono::Utc>>,
    /// Why the payment failed.
    pub errors: Option<PaypalError>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// The receiver and the amount of a payment.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PayoutItemDetail {
    /// The receiver.
    pub receiver: Option<String>,
    /// The amount.
    pub amount: PayoutAmount,
    /// How the receiver is identified.
    pub recipient_type: Option<RecipientType>,
    /// Your own id of the payment.
    pub sender_item_id: Option<String>,
    /// A note to the receiver.
    pub note: Option<String>,
    /// The wallet that receives the payment.
    pub recipient_wallet: Option<RecipientWallet>,
    /// The purpose of the payment.
    pub purpose: Option<PayoutPurpose>,
}

/// The status of a payment.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PayoutItemStatus {
    /// The receiver has the money.
    Success,
    /// The payment failed.
    Failed,
    /// The payment is being processed.
    Pending,
    /// The receiver has no PayPal account yet. The money returns after 30 days.
    Unclaimed,
    /// The receiver did not claim the money and it was returned.
    Returned,
    /// PayPal is reviewing the payment.
    Onhold,
    /// The payment is blocked.
    Blocked,
    /// The payment was refunded.
    Refunded,
    /// The payment was reversed.
    Reversed,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// A currency conversion.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct PayoutConversion {
    /// The amount before the conversion.
    pub from_amount: Option<PayoutAmount>,
    /// The amount after the conversion.
    pub to_amount: Option<PayoutAmount>,
    /// The exchange rate.
    pub exchange_rate: Option<String>,
}

impl IntoField<PayoutAmount> for Money {
    fn into_field(self) -> PayoutAmount {
        PayoutAmount::new(self.currency_code, self.value)
    }
}

impl PayoutItemPayload {
    /// Pays the PayPal account of an email address.
    pub fn to_email(email_address: impl IntoField<String>, amount: impl IntoField<PayoutAmount>) -> Self {
        Self::new(email_address, amount).recipient_type(RecipientType::Email)
    }
}
