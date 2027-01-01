//! Paypal object definitions used in the invoice api.

use crate::payload::{IntoField, payload};
use crate::{data::common::LinkDescription, data::common::*};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

/// Paypal File reference
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileReference {
    /// The ID of the referenced file.
    pub id: String,
    /// The reference URL for the file.
    pub reference_url: String,
    /// Content type
    pub content_type: String,
    /// The date and time when the file was created
    pub create_time: chrono::DateTime<chrono::Utc>,
    /// The size of the file, in bytes.
    pub size: String,
}

#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
/// The payment term type.
pub enum PaymentTermType {
    /// The payment for the invoice is due upon receipt of the invoice.
    DueOnReceipt,
    /// The payment for the invoice is due on the date specified in the invoice.
    DueOnDateSpecified,
    /// The payment for the invoice is due in 10 days.
    #[serde(rename = "NET_10")]
    Net10,
    /// The payment for the invoice is due in 15 days.
    #[serde(rename = "NET_15")]
    Net15,
    /// The payment for the invoice is due in 30 days.
    #[serde(rename = "NET_30")]
    Net30,
    /// The payment for the invoice is due in 45 days.
    #[serde(rename = "NET_45")]
    Net45,
    /// The payment for the invoice is due in 60 days.
    #[serde(rename = "NET_60")]
    Net60,
    /// The payment for the invoice is due in 90 days.
    #[serde(rename = "NET_90")]
    Net90,
    /// The invoice has no payment due date.
    NoDueDate,
}

payload! {
    /// The payment due date for the invoice.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PaymentTerm {
        /// The payment term. Payment can be due upon receipt, a specified date, or in a set number of days
        pub term_type: PaymentTermType,
        optional:
        /// The date when the invoice payment is due,
        pub due_date: chrono::NaiveDate,
    }
}

/// Flow type
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
/// The flow variation
pub enum FlowType {
    /// The invoice sent to multiple recipients.
    MultipleRecipientsGroup,
    /// The invoice sent as a batch.
    Batch,
    /// The regular invoice sent to single recipient.
    RegularSingle,
}

/// Metadata about a resource
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct Metadata {
    /// The date and time when the resource was created
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The email address of the account that created the resource.
    pub created_by: Option<String>,
    /// The date and time when the resource was last edited
    pub last_update_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The email address of the account that last edited the resource.
    pub last_updated_by: Option<String>,
    /// The date and time when the resource was canceled
    pub cancel_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The actor who canceled the resource.
    pub cancelled_by: Option<String>,
    /// The date and time when the resource was first sent
    pub first_sent_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time when the resource was last sent
    pub last_sent_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The email address of the account that last sent the resource.
    pub last_sent_by: Option<String>,
    /// The flow variation that created this invoice
    pub created_by_flow: Option<FlowType>,
    /// The URL for the invoice payer view hosted on paypal.com.
    pub recipient_view_url: Option<String>,
    /// The URL for the invoice merchant view hosted on paypal.com
    pub invoicer_view_url: Option<String>,
}

payload! {
    /// The details of the invoice. Includes the invoice number, date, payment terms, and audit metadata.
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct InvoiceDetail {
        /// The three-character ISO-4217 currency code that identifies the currency.
        pub currency_code: Currency,
        optional:
        /// The reference data. Includes a post office (PO) number.
        pub reference: String,
        /// A note to the invoice recipient. Also appears on the invoice notification email.
        pub note: String,
        /// The general terms of the invoice. Can include return or cancellation policy and other terms and conditions.
        pub terms_and_conditions: String,
        /// A private bookkeeping memo for the user.
        pub memo: String,
        /// An array of PayPal IDs for the files that are attached to an invoice.
        pub attachments: Vec<FileReference>,
        /// The invoice number. Default is the number that is auto-incremented number from the last number.
        pub invoice_number: String,
        /// The invoice date as specificed by the sender
        pub invoice_date: chrono::NaiveDate,
        /// The payment due date for the invoice.
        pub payment_term: PaymentTerm,
        /// The audit metadata
        pub metadata: Metadata,
    }
}

payload! {
    /// A name to be used as recipient, etc.
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct Name {
        optional:
        /// The prefix, or title, to the party's name.
        pub prefix: String,
        /// When the party is a person, the party's given, or first, name.
        pub given_name: String,
        /// When the party is a person, the party's surname or family name.
        /// Also known as the last name. Required when the party is a person.
        /// Use also to store multiple surnames including the matronymic, or mother's, surname.
        pub surname: String,
        /// When the party is a person, the party's middle name. Use also to store multiple middle names including the patronymic, or father's, middle name.
        pub middle_name: String,
        /// The suffix for the party's name.
        pub suffix: String,
        /// DEPRECATED. The party's alternate name. Can be a business name, nickname,
        /// or any other name that cannot be split into first, last name. Required when the party is a business.
        pub alternate_full_name: String,
        /// When the party is a person, the party's full name.
        pub full_name: String,
    }
}

payload! {
    /// Phone information
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct PhoneDetail {
        /// The country calling code (CC), in its canonical international E.164 numbering plan format.
        pub country_code: String,
        /// The national number, in its canonical international E.164 numbering plan format.
        pub national_number: String,
        optional:
        /// The extension number.
        pub extension_number: String,
        /// The phone type.
        pub phone_type: PhoneType,
    }
}

payload! {
    /// The invoicer information.
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct InvoicerInfo {
        optional:
        /// The business name of the party.
        pub business_name: String,
        /// The first and Last name of the invoicer.
        pub name: Name,
        /// The address of the invoicer.
        pub address: Address,
        /// The invoicer email address, which must be listed in the user's PayPal profile.
        /// If you omit this value, notifications are sent from and to the primary email address but do not appear on the invoice.
        pub email_address: String,
        /// An array of invoicer's phone numbers. The invoicer can choose to hide the phone number on the invoice.
        pub phones: Vec<PhoneDetail>,
        /// The invoicer's website.
        pub website: String,
        /// The invoicer's tax ID.
        pub tax_id: String,
        /// Any additional information. Includes business hours.
        pub additional_notes: String,
        /// The full URL to an external logo image. The logo image must not be larger than 250 pixels wide by 90 pixels high.
        pub logo_url: String,
    }
}

payload! {
    /// Billing information
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct BillingInfo {
        optional:
        /// The business name of the party.
        pub business_name: String,
        /// The first and Last name of the recipient.
        pub name: Name,
        /// The address of the recipient.
        pub address: Address,
        /// The invoice recipient email address. If you omit this value, the invoice is payable and a notification email is not sent.
        pub email_address: String,
        /// The invoice recipient's phone numbers. Extension number is not supported.
        pub phones: Vec<PhoneDetail>,
        /// Any additional information about the recipient. Maximum length: 40.
        pub additional_info: String,
        /// The language in which to show the invoice recipient's email message. Used only when the recipient does not have a PayPal account
        pub language: String,
    }
}

payload! {
    /// Contact information
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct ContactInformation {
        optional:
        /// The business name of the party.
        pub business_name: String,
        /// The first and Last name of the recipient.
        pub name: Name,
        /// The address of the recipient.
        pub address: Address,
    }
}

payload! {
    /// Recipient information
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct RecipientInfo {
        optional:
        /// The billing information for the invoice recipient. Includes name, address, email, phone, and language.
        pub billing_info: BillingInfo,
        /// The recipient's shipping information. Includes the user's contact information, which includes name and address.
        pub shipping_info: ContactInformation,
    }
}

payload! {
    /// Tax information
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct Tax {
        /// The name of the tax applied on the invoice items.
        pub name: String,
        /// The tax rate. Value is from 0 to 100. Supports up to five decimal places.
        pub percent: String,
        optional:
        /// The calculated tax amount. The tax amount is added to the item total.
        pub amount: Money,
    }
}

payload! {
    /// Discount information
    #[derive(Debug, Serialize, Deserialize, Clone, Default)]
    pub struct Discount {
        optional:
        /// The discount as a percentage value. Value is from 0 to 100. Supports up to five decimal places.
        pub percent: String,
        /// The invoice level discount amount. Value is from 0 to 1000000. Supports up to two decimal places.
        pub amount: Money,
    }
}

/// The unit of measure for the invoiced item.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UnitOfMeasure {
    /// The unit of measure is quantity. This invoice template is typically used for physical goods.
    Quantity,
    /// The unit of measure is hours. This invoice template is typically used for services.
    Hours,
    /// The unit of measure is amount. This invoice template is typically used when only amount is required.
    Amount,
}

payload! {
    /// Item information
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct Item {
        /// The item name for the invoice line item.
        pub name: String,
        /// The quantity of the item that the invoicer provides to the payer. Value is from -1000000 to 1000000. Supports up to five decimal places.
        pub quantity: String,
        /// The unit price of the item. This does not include tax and discount. Value is from -1000000 to 1000000. Supports up to two decimal places.
        pub unit_amount: Money,
        optional:
        /// The ID of the invoice line item.
        /// Read only.
        pub id: String,
        /// The item description for the invoice line item.
        pub description: String,
        /// The tax associated with the item. The tax amount is added to the item total. Value is from 0 to 100. Supports up to five decimal places.
        pub tax: Tax,
        /// The date when the item or service was provided.
        pub item_date: chrono::NaiveDate,
        /// Discount as a percent or amount at invoice level. The invoice discount amount is subtracted from the item total.
        pub discount: Discount,
        /// The unit of measure for the invoiced item. For AMOUNT the unit_amount and quantity are not shown on the invoice.
        pub unit_of_measure: UnitOfMeasure,
    }
}

payload! {
    /// The partial payment details.
    #[derive(Debug, Serialize, Deserialize, Clone, Default)]
    pub struct PartialPayment {
        optional:
        /// Indicates whether the invoice allows a partial payment. If false, the invoice must be paid in full. If true, the invoice allows partial payments.
        pub allow_partial_payment: bool,
        /// The minimum amount allowed for a partial payment. Valid only when allow_partial_payment is true.
        pub minimum_amount_due: Money,
    }
}

payload! {
    /// The invoice configuration details. Includes partial payment, tip, and tax calculated after discount.
    #[derive(Debug, Serialize, Deserialize, Clone, Default)]
    pub struct Configuration {
        optional:
        /// Indicates whether the tax is calculated before or after a discount. If false, the tax is calculated before a discount. If true, the tax is calculated after a discount.
        pub tax_calculated_after_discount: bool,
        /// Indicates whether the unit price includes tax.
        pub tax_inclusive: bool,
        /// Indicates whether the invoice enables the customer to enter a tip amount during payment.
        /// If true, the invoice shows a tip amount field so that the customer can enter a tip amount. If false, the invoice does not show a tip amount field.
        pub allow_tip: bool,
        /// The partial payment details. Includes the minimum amount that the invoicer wants the payer to pay.
        pub partial_payment: PartialPayment,
        /// The template ID. The template determines the layout of the invoice. Includes which fields to show and hide. Default: PayPal system template.
        pub template_id: String,
    }
}

payload! {
    /// The discount
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct AggregatedDiscount {
        optional:
        /// The discount as a percent or amount at invoice level. The invoice discount amount is subtracted from the item total.
        pub invoice_discount: Discount,
        /// The discount as a percent or amount at item level. The item discount amount is subtracted from each item amount.
        pub item_discount: Money,
    }
}

payload! {
    /// The shipping fee
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct ShippingCost {
        optional:
        /// The shipping amount. Value is from 0 to 1000000. Supports up to two decimal places.
        pub amount: Money,
        /// The tax associated with the shipping.
        pub tax: Tax,
    }
}

payload! {
    /// The custom amount to apply to an invoice
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct CustomAmount {
        /// The label to the custom amount of the invoice.
        pub label: String,
        optional:
        /// The custom amount value. Value is from -1000000 to 1000000. Supports up to two decimal places.
        pub amount: Money,
    }
}

payload! {
    /// The breakdown of the amount. Breakdown provides details such as total item amount, total tax amount, custom amount, shipping and discounts, if any.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct Breakdown {
        optional:
        /// The subtotal for all items. Must equal the sum of (items[].unit_amount * items[].quantity) for all items.
        pub item_total: Money,
        /// The discount can be at the item or invoice level, or both. Can be applied as a percent or amount. If you provide both amount and percent, amount takes precedent.
        pub discount: AggregatedDiscount,
        /// The aggregated amount of the item and shipping taxes.
        pub tax_total: Money,
        /// The shipping fee for all items. Includes tax on shipping.
        pub shipping: ShippingCost,
        /// The custom amount to apply to an invoice. If you include a label, you must include the custom amount.
        pub custom: CustomAmount,
    }
}

payload! {
    without_new
    /// Represents an amount of money.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct Amount {
        /// The [three-character ISO-4217 currency code](https://developer.paypal.com/docs/integration/direct/rest/currency-codes/) that identifies the currency.
        pub currency_code: Currency,
        /// The value, which might be:
        /// - An integer for currencies like JPY that are not typically fractional.
        /// - A decimal fraction for currencies like TND that are subdivided into thousandths.
        ///
        /// For the required number of decimal places for a currency code, see [Currency Codes](https://developer.paypal.com/docs/api/reference/currency-codes/).
        pub value: String,
        optional:
        /// The breakdown of the amount. Breakdown provides details such as total item amount, total tax amount, custom amount, shipping and discounts, if any.
        pub breakdown: Breakdown,
    }
}

impl Amount {
    /// Creates a new amount with the required values.
    pub fn new(currency_code: Currency, value: impl ToString) -> Self {
        Amount {
            currency_code,
            value: value.to_string(),
            breakdown: None,
        }
    }
}

/// The payment type in an invoicing flow
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentType {
    /// The payment type is PayPal.
    Paypal,
    /// The payment type is an external cash or a check payment.
    External,
}

/// The payment mode or method through which the invoicer can accept the payment.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentMethod {
    /// Payments can be received through bank transfers.
    BankTransfer,
    /// Payments can be received as cash.
    Cash,
    /// Payments can be received as check.
    Check,
    /// Payments can be received through credit card payments.
    CreditCard,
    /// Payments can be received through debit card payments.
    DebitCard,
    /// Payments can be received through paypal payments.
    #[default]
    Paypal,
    /// Payments can be received through wire transfer.
    WireTransfer,
    /// Payments can be received through other modes.
    Other,
}

payload! {
    /// Payment detail
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PaymentDetail {
        /// The payment mode or method through which the invoicer can accept the payment.
        pub method: PaymentMethod,
        optional:
        /// The payment type in an invoicing flow which can be PayPal or an external cash or check payment.
        pub r#type: PaymentType,
        /// The ID for a PayPal payment transaction. Required for the PAYPAL payment type.
        pub payment_id: String,
        /// The date when the invoice was paid.
        pub payment_date: chrono::NaiveDate,
        /// A note associated with an external cash or check payment.
        pub note: String,
        /// The payment amount to record against the invoice. If you omit this parameter, the total invoice amount is marked as paid. This amount cannot exceed the amount due.
        pub amount: Money,
        /// The recipient's shipping information. Includes the user's contact information, which includes name and address.
        pub shipping_info: ContactInformation,
    }
}

/// Payments registered against the invoice
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Payments {
    /// The aggregated payment amounts against this invoice.
    /// Read only.
    pub paid_amount: Option<Money>,
    /// An array of payment details for the invoice. The payment details of the invoice like payment type, method, date, discount and transaction type.
    /// Read only.
    pub transactions: Option<Vec<PaymentDetail>>,
}

payload! {
    /// Refund details
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct RefundDetail {
        /// The payment mode or method through which the invoicer can accept the payments.
        pub method: PaymentMethod,
        optional:
        /// The PayPal refund type. Indicates whether the refund was paid through PayPal or externally in the invoicing flow.
        pub r#type: PaymentType,
        /// The ID for a PayPal payment transaction. Required for the PAYPAL payment type.
        pub refund_id: String,
        /// The date when the invoice was refunded.
        pub refund_date: chrono::NaiveDate,
        /// The amount to record as refunded. If you omit the amount, the total invoice paid amount is recorded as refunded.
        pub amount: Money,
    }
}

/// List of refunds
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct Refunds {
    /// The aggregated refund amounts.
    /// Read only.
    pub refund_amount: Option<Money>,
    /// An array of refund details for the invoice. Includes the refund type, date, amount, and method.
    /// Read only.
    pub transactions: Option<Vec<RefundDetail>>,
}

/// The status of the invoice
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum Status {
    ///  The invoice is in draft state. It is not yet sent to the payer.
    Draft,
    /// The invoice has been sent to the payer. The payment is awaited from the payer.
    Sent,
    /// The invoice is scheduled on a future date. It is not yet sent to the payer.
    Scheduled,
    /// The payer has paid for the invoice.
    Paid,
    /// The invoice is marked as paid by the invoicer.
    MarkedAsPaid,
    /// The invoice has been cancelled by the invoicer.
    Cancelled,
    /// The invoice has been refunded by the invoicer.
    Refunded,
    /// The payer has partially paid for the invoice.
    PartiallyPaid,
    /// The invoice has been partially refunded by the invoicer.
    PartiallyRefunded,
    /// The invoice is marked as refunded by the invoicer.
    MarkedAsRefunded,
    /// The invoicer is yet to receive the payment from the payer for the invoice.
    Unpaid,
    /// The invoicer is yet to receive the payment for the invoice. It is under pending review.
    PaymentPending,
    /// PayPal cancelled the invoice.
    AutoCancelled,
    /// The invoice was paid outside of PayPal.
    PaidExternal,
    /// The invoice was refunded outside of PayPal.
    RefundedExternal,
    /// The invoice was shared with the payer as a link.
    Shared,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// An invoice payload
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct InvoicePayload {
        /// The details of the invoice. Includes the invoice number, date, payment terms, and audit metadata.
        pub detail: InvoiceDetail,
        /// An array of invoice line item information.
        pub items: Vec<Item>,
        optional:
        /// The invoicer information. Includes the business name, email, address, phone, fax, tax ID, additional notes, and logo URL.
        pub invoicer: InvoicerInfo,
        /// The billing and shipping information. Includes name, email, address, phone and language.
        pub primary_recipients: Vec<RecipientInfo>,
        /// An array of one or more CC: emails to which notifications are sent.
        /// If you omit this parameter, a notification is sent to all CC: email addresses that are part of the invoice.
        pub additional_recipients: Vec<String>,
        /// The invoice configuration details. Includes partial payment, tip, and tax calculated after discount.
        pub configuration: Configuration,
        /// The invoice amount summary of item total, discount, tax total and shipping..
        pub amount: Amount,
        /// List of payments registered against the invoice.
        pub payments: Payments,
        /// List of refunds against this invoice. The invoicing refund details includes refund type, date, amount, and method.
        pub refunds: Refunds,
    }
}

/// Definition: <https://developer.paypal.com/docs/api/invoicing/v2/#invoices_get>
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Invoice {
    /// The ID of the invoice.
    pub id: String,
    /// The parent ID to an invoice that defines the group invoice to which the invoice is related.
    pub parent_id: Option<String>,
    /// The status of the invoice.
    pub status: Status,
    /// The details of the invoice. Includes the invoice number, date, payment terms, and audit metadata.
    pub detail: InvoiceDetail,
    /// The invoicer information. Includes the business name, email, address, phone, fax, tax ID, additional notes, and logo URL.
    pub invoicer: Option<InvoicerInfo>,
    /// The billing and shipping information. Includes name, email, address, phone and language.
    pub primary_recipients: Option<Vec<RecipientInfo>>,
    /// An array of one or more CC: emails to which notifications are sent.
    /// If you omit this parameter, a notification is sent to all CC: email addresses that are part of the invoice.
    pub additional_recipients: Option<Vec<String>>,
    /// An array of invoice line item information.
    pub items: Option<Vec<Item>>,
    /// The invoice configuration details. Includes partial payment, tip, and tax calculated after discount.
    pub configuration: Option<Configuration>,
    /// The invoice amount summary of item total, discount, tax total and shipping..
    pub amount: Amount,
    /// The due amount, which is the balance amount outstanding after payments.
    pub due_amount: Option<Money>,
    /// The amount paid by the payer as gratuity to the invoicer.
    pub gratuity: Option<Money>,
    /// List of payments registered against the invoice..
    pub payments: Option<Payments>,
    /// List of refunds against this invoice. The invoicing refund details includes refund type, date, amount, and method.
    pub refunds: Option<Refunds>,
    /// An array of request-related HATEOAS links.
    pub links: Option<Vec<LinkDescription>>,
}

/// A invoice list
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InvoiceList {
    /// Total items. Returned only when the query asks for it.
    pub total_items: Option<i64>,
    /// Total pages. Returned only when the query asks for it.
    pub total_pages: Option<i64>,
    /// The invoices
    #[serde(default)]
    pub items: Vec<Invoice>,
    /// HATEOAS links
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

payload! {
    /// Cancel invoice reason
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct CancelReason {
        optional:
        /// The subject of the email that is sent as a notification to the recipient.
        pub subject: String,
        /// A note to the payer.
        pub note: String,
        /// Indicates whether to send a copy of the email to the merchant.
        pub send_to_invoicer: bool,
        /// Indicates whether to send a copy of the email to the recipient.
        pub send_to_recipient: bool,
        /// An array of one or more CC: emails to which notifications are sent.
        /// If you omit this parameter, a notification is sent to all CC: email addresses that are part of the invoice.
        pub additional_recipients: Vec<String>,
    }
}

payload! {
    /// Send Invoice Payload
    #[derive(Debug, Serialize, Deserialize, Default, Clone)]
    pub struct SendInvoicePayload {
        optional:
        /// An array of one or more CC: emails to which notifications are sent.
        /// If you omit this parameter, a notification is sent to all CC: email addresses that are part of the invoice.
        pub additional_recipients: Vec<String>,
        /// A note to the payer.
        pub note: String,
        /// Indicates whether to send a copy of the email to the merchant.
        pub send_to_invoicer: bool,
        /// Indicates whether to send a copy of the email to the recipient.
        pub send_to_recipient: bool,
        /// The subject of the email that is sent as a notification to the recipient.
        pub subject: String,
    }
}

/// The reference to a recorded payment.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone)]
pub struct PaymentReference {
    /// The ID for the invoice payment.
    pub payment_id: String,
}

/// The reference to a recorded refund.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone)]
pub struct RefundReference {
    /// The ID for the invoice refund.
    pub refund_id: String,
}

impl IntoField<Amount> for Money {
    fn into_field(self) -> Amount {
        Amount::new(self.currency_code, self.value)
    }
}

impl RecipientInfo {
    /// Bills the owner of an email address.
    pub fn from_email(email_address: impl IntoField<String>) -> Self {
        Self::new().billing_info(BillingInfo::new().email_address(email_address))
    }
}

payload! {
    /// Selects the invoices to return. Every field that is set has to match.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct InvoiceSearch {
        optional:
        /// The start of the email address of the recipient.
        pub recipient_email: String,
        /// The start of the first name of the recipient.
        pub recipient_first_name: String,
        /// The start of the last name of the recipient.
        pub recipient_last_name: String,
        /// The start of the business name of the recipient.
        pub recipient_business_name: String,
        /// The start of the invoice number.
        pub invoice_number: String,
        /// The statuses.
        pub status: Vec<Status>,
        /// The reference, such as a purchase order number.
        pub reference: String,
        /// The currency.
        pub currency_code: Currency,
        /// A part of your private note.
        pub memo: String,
        /// The total amount.
        pub total_amount_range: AmountRange,
        /// The invoice date.
        pub invoice_date_range: DateRange,
        /// The due date.
        pub due_date_range: DateRange,
        /// The payment date.
        pub payment_date_range: TimeRange,
        /// The creation date.
        pub creation_date_range: TimeRange,
        /// Whether the invoice is archived.
        pub archived: bool,
    }
}

payload! {
    /// A range of amounts.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct AmountRange {
        /// The lowest amount.
        pub lower_amount: Money,
        /// The highest amount.
        pub upper_amount: Money,
    }
}

payload! {
    /// A range of dates.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct DateRange {
        /// The first date.
        pub start: chrono::NaiveDate,
        /// The last date.
        pub end: chrono::NaiveDate,
    }
}

payload! {
    /// A range of times.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TimeRange {
        /// The start.
        pub start: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
        /// The end.
        pub end: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
    }
}

/// The QR code of an invoice.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone)]
pub struct QrCode {
    /// The image, as the content of a png file.
    pub png: Vec<u8>,
}

payload! {
    /// A template to create, or the new version of one.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TemplatePayload {
        /// The name. Each template needs a different one.
        pub name: String,
        /// What an invoice from the template starts with.
        pub template_info: TemplateInfo,
        optional:
        /// Whether new invoices use this template.
        pub default_template: bool,
        /// The unit of the items.
        pub unit_of_measure: UnitOfMeasure,
        /// Which fields are shown.
        pub settings: TemplateSettings,
    }
}

payload! {
    /// What an invoice from a template starts with.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TemplateInfo {
        /// The currency, notes and terms.
        pub detail: InvoiceDetail,
        optional:
        /// The invoicer.
        pub invoicer: InvoicerInfo,
        /// The recipients.
        pub primary_recipients: Vec<RecipientInfo>,
        /// The email addresses that get a copy.
        pub additional_recipients: Vec<String>,
        /// The items.
        pub items: Vec<Item>,
        /// The configuration.
        pub configuration: Configuration,
    }
}

payload! {
    /// Which fields a template shows.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct TemplateSettings {
        optional:
        /// The fields of the items.
        pub template_item_settings: Vec<TemplateSetting>,
        /// The fields of the subtotal.
        pub template_subtotal_settings: Vec<TemplateSetting>,
    }
}

payload! {
    /// Whether a template shows a field.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TemplateSetting {
        /// The field, such as `items.date`, `items.tax`, `discount` or `shipping`.
        pub field_name: String,
        /// Whether it is shown.
        pub display_preference: DisplayPreference,
    }
}

payload! {
    /// Whether a field is shown.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct DisplayPreference {
        /// Whether the field is hidden.
        pub hidden: bool,
    }
}

/// A template for invoices.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InvoiceTemplate {
    /// The id of the template.
    pub id: String,
    /// The name.
    pub name: Option<String>,
    /// What an invoice from the template starts with.
    pub template_info: Option<TemplateInfo>,
    /// Whether new invoices use this template.
    pub default_template: Option<bool>,
    /// Whether PayPal made this template. It cannot be changed then.
    pub standard_template: Option<bool>,
    /// The unit of the items.
    pub unit_of_measure: Option<UnitOfMeasure>,
    /// Which fields are shown.
    pub settings: Option<TemplateSettings>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// The templates of an account.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct TemplateList {
    /// The templates.
    #[serde(default)]
    pub templates: Vec<InvoiceTemplate>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

payload! {
    /// The size and the target of a QR code.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct QrCodeParams {
        optional:
        /// The width in pixels, from 150 to 500. The default is 500.
        pub width: u32,
        /// The height in pixels, from 150 to 500. The default is 500.
        pub height: u32,
        /// What the code opens: `pay`, which is the default, or `details`.
        pub action: String,
    }
}
