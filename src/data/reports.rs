//! Paypal object definitions used by the transaction search api.

use crate::payload::payload;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::{Currency, InternationalPhone, LinkDescription, Money};

payload! {
    /// Selects the transactions to return.
    ///
    /// A transaction shows up a few hours after it was made.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TransactionSearch {
        /// The start of the period. Up to three years ago.
        pub start_date: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
        /// The end of the period, up to 31 days after the start.
        pub end_date: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
        optional:
        /// The details to return, such as `transaction_info,payer_info`, or `all`. The default is `transaction_info`.
        pub fields: String,
        /// Returns only the transaction with this id.
        pub transaction_id: String,
        /// Returns only this [type](https://developer.paypal.com/docs/transaction-search/transaction-event-codes/), such as `T0006` for a checkout.
        pub transaction_type: String,
        /// Returns only this status: `D` for denied, `P` for pending, `S` for successful or `V` for reversed.
        pub transaction_status: String,
        /// Returns only amounts in this range, as `500 TO 1005` in cents. Needs the currency too.
        pub transaction_amount: String,
        /// Returns only this currency.
        pub transaction_currency: Currency,
        /// Returns only `CREDITCARD` or `DEBITCARD`.
        pub payment_instrument_type: String,
        /// Whether to leave out what did not change the balance: `Y`, which is the default, or `N`.
        pub balance_affecting_records_only: String,
        /// The number of items on a page, up to 500. The default is 100.
        pub page_size: u32,
        /// The number of the page, starting at 1.
        pub page: u32,
    }
}

/// A page of transactions.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionReport {
    /// The transactions.
    #[serde(default)]
    pub transaction_details: Vec<TransactionDetail>,
    /// The id of your account.
    pub account_number: Option<String>,
    /// The start of the period.
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
    /// The end of the period.
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
    /// The time up to which transactions are included.
    pub last_refreshed_datetime: Option<chrono::DateTime<chrono::Utc>>,
    /// The number of the page.
    pub page: Option<u32>,
    /// The total number of transactions.
    pub total_items: Option<i64>,
    /// The total number of pages.
    pub total_pages: Option<i64>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// A transaction. Has only the details that the search asked for.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionDetail {
    /// The transaction itself.
    pub transaction_info: Option<TransactionInfo>,
    /// Who paid.
    pub payer_info: Option<TransactionPayer>,
    /// Where the items went.
    pub shipping_info: Option<TransactionShipping>,
    /// What was bought.
    pub cart_info: Option<TransactionCart>,
}

/// The main facts of a transaction.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionInfo {
    /// The id of the transaction.
    pub transaction_id: Option<String>,
    /// The id of the other account.
    pub paypal_account_id: Option<String>,
    /// The id of what the transaction belongs to.
    pub paypal_reference_id: Option<String>,
    /// What the reference is.
    pub paypal_reference_id_type: Option<ReferenceType>,
    /// The type of the transaction, such as `T0006` for a checkout.
    pub transaction_event_code: Option<String>,
    /// The date and time of the transaction.
    pub transaction_initiation_date: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time of the last change.
    pub transaction_updated_date: Option<chrono::DateTime<chrono::Utc>>,
    /// The amount. Negative if it left your account.
    pub transaction_amount: Option<Money>,
    /// The fee of PayPal.
    pub fee_amount: Option<Money>,
    /// The discount.
    pub discount_amount: Option<Money>,
    /// The insurance.
    pub insurance_amount: Option<Money>,
    /// The sales tax.
    pub sales_tax_amount: Option<Money>,
    /// The shipping charges.
    pub shipping_amount: Option<Money>,
    /// The discount on shipping.
    pub shipping_discount_amount: Option<Money>,
    /// The tax on shipping.
    pub shipping_tax_amount: Option<Money>,
    /// Other charges.
    pub other_amount: Option<Money>,
    /// The tip.
    pub tip_amount: Option<Money>,
    /// The status: `D` for denied, `P` for pending, `S` for successful or `V` for reversed.
    pub transaction_status: Option<String>,
    /// The subject.
    pub transaction_subject: Option<String>,
    /// The note of the payer.
    pub transaction_note: Option<String>,
    /// Your own invoice number.
    pub invoice_id: Option<String>,
    /// Your own id.
    pub custom_field: Option<String>,
    /// The reference of the bank.
    pub bank_reference_id: Option<String>,
    /// The balance after the transaction.
    pub ending_balance: Option<Money>,
    /// The available balance after the transaction.
    pub available_balance: Option<Money>,
    /// The seller protection: `01` for eligible, `02` for not eligible or `03` for partially eligible.
    pub protection_eligibility: Option<String>,
    /// The payment method.
    pub payment_method_type: Option<String>,
    /// The payment instrument.
    pub instrument_type: Option<String>,
    /// The kind of payment instrument.
    pub instrument_sub_type: Option<String>,
}

/// What a transaction belongs to.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ReferenceType {
    /// An order.
    Odr,
    /// Another transaction.
    Txn,
    /// A subscription.
    Sub,
    /// A preapproved payment.
    Pap,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Who paid.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionPayer {
    /// The id of the account.
    pub account_id: Option<String>,
    /// The email address.
    pub email_address: Option<String>,
    /// The phone number.
    pub phone_number: Option<InternationalPhone>,
    /// Whether the address is confirmed: `Y` or `N`.
    pub address_status: Option<String>,
    /// Whether the account is verified: `Y` or `N`.
    pub payer_status: Option<String>,
    /// The name.
    pub payer_name: Option<TransactionName>,
    /// The two-letter country code.
    pub country_code: Option<String>,
    /// The address.
    pub address: Option<TransactionAddress>,
}

/// A name.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionName {
    /// The first name.
    pub given_name: Option<String>,
    /// The last name.
    pub surname: Option<String>,
    /// The full name, or the name of a business.
    pub alternate_full_name: Option<String>,
    /// The full name.
    pub full_name: Option<String>,
}

/// An address, as the transaction search writes it.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionAddress {
    /// The first line.
    pub line1: Option<String>,
    /// The second line.
    pub line2: Option<String>,
    /// The city.
    pub city: Option<String>,
    /// The state or province.
    pub state: Option<String>,
    /// The postal code.
    pub postal_code: Option<String>,
    /// The two-letter country code.
    pub country_code: Option<String>,
}

/// Where the items of a transaction went.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionShipping {
    /// The name of the recipient.
    pub name: Option<String>,
    /// The shipping method.
    pub method: Option<String>,
    /// The address.
    pub address: Option<TransactionAddress>,
}

/// What was bought.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionCart {
    /// The items.
    #[serde(default)]
    pub item_details: Vec<TransactionItem>,
    /// Whether the prices include the tax.
    pub tax_inclusive: Option<bool>,
    /// The id of the PayPal invoice.
    pub paypal_invoice_id: Option<String>,
}

/// An item of a transaction.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TransactionItem {
    /// Your own code of the item.
    pub item_code: Option<String>,
    /// The name.
    pub item_name: Option<String>,
    /// The description.
    pub item_description: Option<String>,
    /// The quantity.
    pub item_quantity: Option<String>,
    /// The price of one.
    pub item_unit_price: Option<Money>,
    /// The price of all.
    pub item_amount: Option<Money>,
    /// The discount.
    pub discount_amount: Option<Money>,
    /// The tax percentage.
    pub tax_percentage: Option<String>,
    /// The total with taxes and charges.
    pub total_item_amount: Option<Money>,
    /// The invoice number.
    pub invoice_number: Option<String>,
}

payload! {
    /// Selects the balances to return.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct BalanceQuery {
        optional:
        /// The time of the balances. The default is now.
        pub as_of_time: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
        /// The currency, or `ALL`, which is the default.
        pub currency_code: String,
    }
}

/// The balances of your account.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct BalanceReport {
    /// The balance of each currency.
    #[serde(default)]
    pub balances: Vec<Balance>,
    /// The id of your account.
    pub account_id: Option<String>,
    /// The time of the balances.
    pub as_of_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The time up to which transactions are included.
    pub last_refresh_time: Option<chrono::DateTime<chrono::Utc>>,
}

/// The balance of a currency.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Balance {
    /// The currency.
    pub currency: Currency,
    /// Whether this is the primary currency of the account.
    pub primary: Option<bool>,
    /// The total.
    pub total_balance: Money,
    /// What can be used.
    pub available_balance: Option<Money>,
    /// What PayPal holds back.
    pub withheld_balance: Option<Money>,
}
