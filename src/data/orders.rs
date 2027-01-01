//! Paypal object definitions used by the orders api.

use super::common::*;
use super::payment::{Authorization, Capture, Refund};
pub use super::payment_source::*;
use crate::payload::{IntoField, payload};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

/// The intent to either capture payment immediately or authorize a payment for an order after order creation.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Intent {
    /// The merchant intends to capture payment immediately after the customer makes a payment.
    #[default]
    Capture,
    /// The merchant intends to authorize a payment and place funds on hold after the customer makes a payment.
    /// Authorized payments are guaranteed for up to three days but are available to capture for up to 29 days.
    /// After the three-day honor period, the original authorized payment expires and you must re-authorize the payment.
    /// You must make a separate request to capture payments on demand.
    /// This intent is not supported when you have more than one `purchase_unit` within your order.
    Authorize,
}

payload! {
    /// Represents a payer name.
    ///
    /// <https://developer.paypal.com/docs/api/orders/v2/#definition-payer.name>
    #[derive(Debug, Default, Serialize, Deserialize, Eq, PartialEq, Clone)]
    pub struct PayerName {
        optional:
        /// When the party is a person, the party's given, or first, name.
        pub given_name: String,
        /// When the party is a person, the party's surname or family name. Also known as the last name.
        /// Required when the party is a person. Use also to store multiple surnames including the matronymic, or mother's, surname.
        pub surname: String,
    }
}

payload! {
    /// The phone number, in its canonical international E.164 numbering plan format.
    #[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone)]
    pub struct PhoneNumber {
        /// The national number, in its canonical international E.164 numbering plan format.
        /// The combined length of the country calling code (CC) and the national number must not be greater than 15 digits.
        /// The national number consists of a national destination code (NDC) and subscriber number (SN).
        pub national_number: String,
    }
}

payload! {
    /// The phone number of the customer. Available only when you enable the
    /// Contact Telephone Number option in the Profile & Settings for the merchant's PayPal account.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct Phone {
        /// The phone number
        pub phone_number: PhoneNumber,
        optional:
        /// The phone type.
        pub phone_type: PhoneType,
    }
}

/// The customer's tax ID type. Supported for the PayPal payment method only.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[allow(non_camel_case_types)]
pub enum TaxIdType {
    /// The individual tax ID type.
    #[serde(rename = "BR_CPF")]
    BR_CPF,
    /// The business tax ID type.
    #[serde(rename = "BR_CNPJ")]
    BR_CNPJ,
}

payload! {
    /// The tax information of the payer.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TaxInfo {
        /// The customer's tax ID. Supported for the PayPal payment method only.
        /// Typically, the tax ID is 11 characters long for individuals and 14 characters long for businesses.
        pub tax_id: String,
        /// The customer's tax ID type. Supported for the PayPal payment method only.
        pub tax_id_type: TaxIdType,
    }
}

payload! {
    /// The customer who approves and pays for the order. The customer is also known as the payer.
    ///
    /// <https://developer.paypal.com/docs/api/orders/v2/#definition-payer>
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct Payer {
        optional:
        /// The name of the payer.
        pub name: PayerName,
        /// The email address of the payer.
        pub email_address: String,
        /// The PayPal-assigned ID for the payer.
        pub payer_id: String,
        /// The phone number of the customer. Available only when you enable the Contact
        /// Telephone Number option in the Profile & Settings for the merchant's PayPal account.
        pub phone: Phone,
        /// The birth date of the payer in YYYY-MM-DD format.
        pub birth_date: String,
        /// The tax information of the payer. Required only for Brazilian payer's.
        pub tax_info: TaxInfo,
        /// The address of the payer.
        pub address: Address,
    }
}

payload! {
    /// Breakdown provides details such as total item amount, total tax amount, shipping, handling, insurance, and discounts, if any.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct Breakdown {
        optional:
        /// The subtotal for all items. Required if the request includes purchase_units[].items[].unit_amount.
        /// Must equal the sum of (items[].unit_amount * items[].quantity) for all items.
        pub item_total: Money,
        /// The shipping fee for all items within a given purchase_unit.
        pub shipping: Money,
        /// The handling fee for all items within a given purchase_unit.
        pub handling: Money,
        /// The total tax for all items. Required if the request includes purchase_units.items.tax. Must equal the sum of (items[].tax * items[].quantity) for all items.
        pub tax_total: Money,
        /// The insurance fee for all items within a given purchase_unit.
        pub insurance: Money,
        /// The shipping discount for all items within a given purchase_unit.
        pub shipping_discount: Money,
        /// The discount for all items within a given purchase_unit.
        pub discount: Money,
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
        /// The breakdown of the amount.
        pub breakdown: Breakdown,
    }
}

impl Amount {
    /// Creates a new amount with the required values.
    pub fn new(currency: Currency, value: impl ToString) -> Self {
        Amount {
            currency_code: currency,
            value: value.to_string(),
            breakdown: None,
        }
    }

    /// Creates a new amount with the EUR currency.
    pub fn eur(value: impl ToString) -> Self {
        Amount {
            currency_code: Currency::EUR,
            value: value.to_string(),
            breakdown: None,
        }
    }

    /// Creates a new amount with the USD currency.
    pub fn usd(value: impl ToString) -> Self {
        Amount {
            currency_code: Currency::USD,
            value: value.to_string(),
            breakdown: None,
        }
    }
}

payload! {
    /// The merchant who receives payment for this transaction.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct Payee {
        optional:
        /// The email address of merchant.
        pub email_address: String,
        /// The encrypted PayPal account ID of the merchant.
        pub merchant_id: String,
    }
}

payload! {
    /// Fees, commissions, tips, or donations
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PlatformFee {
        /// The fee for this transaction.
        pub amount: Money,
        optional:
        /// The merchant who receives payment for this transaction.
        pub payee: Payee,
    }
}

/// The funds that are held on behalf of the merchant
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DisbursementMode {
    /// The funds are released to the merchant immediately.
    #[default]
    Instant,
    /// The funds are held for a finite number of days. The actual duration depends on the region and type of integration.
    /// You can release the funds through a referenced payout.
    /// Otherwise, the funds disbursed automatically after the specified duration.
    Delayed,
}

payload! {
    /// Any additional payment instructions for PayPal Commerce Platform customers.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PaymentInstruction {
        optional:
        /// An array of various fees, commissions, tips, or donations.
        pub platform_fees: Vec<PlatformFee>,
        /// The funds that are held on behalf of the merchant.
        pub disbursement_mode: DisbursementMode,
    }
}

/// The item category type.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ItemCategoryType {
    /// Goods that are stored, delivered, and used in their electronic format.
    /// This value is not currently supported for API callers that leverage
    /// the [PayPal for Commerce Platform](https://www.paypal.com/us/webapps/mpp/commerce-platform) product.
    #[default]
    DigitalGoods,
    /// A tangible item that can be shipped with proof of delivery.
    PhysicalGoods,

    /// A contribution or gift for which no good or service is exchanged, usually to a not for profit organization.
    Donation,
}

payload! {
    /// The name of the person to whom to ship the items.
    #[derive(Debug, Default, Serialize, Deserialize, Eq, PartialEq, Clone)]
    pub struct ShippingDetailName {
        optional:
        /// The name of the person to whom to ship the items. Supports only the full_name property.
        pub full_name: String,
    }
}

payload! {
    /// The name and address of the person to whom to ship the items.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct ShippingDetail {
        optional:
        /// The name of the person to whom to ship the items. Supports only the full_name property.
        pub name: ShippingDetailName,
        /// The address of the person to whom to ship the items.
        pub address: Address,
        /// How the items reach the buyer.
        pub shipping_type: ShippingType as "type",
        /// The shipments. Set by PayPal.
        pub trackers: Vec<OrderTracker>,
    }
}

payload! {
    /// Represents an item.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct Item {
        /// The item name or title.
        pub name: String,
        /// The item price or rate per unit.
        /// If you specify unit_amount, purchase_units[].amount.breakdown.item_total is required. Must equal unit_amount * quantity for all items.
        pub unit_amount: Money,
        /// The item quantity. Must be a whole number.
        pub quantity: String,
        optional:
        /// The item tax for each unit. If tax is specified, purchase_units[].amount.breakdown.tax_total is required. Must equal tax * quantity for all items.
        pub tax: Money,
        /// The detailed item description.
        pub description: String,
        /// The stock keeping unit (SKU) for the item.
        pub sku: String,
        /// The item category type
        pub category: ItemCategoryType,
        /// The page of the item. Visible to the buyer.
        pub url: String,
        /// The image of the item. Visible to the buyer.
        pub image_url: String,
    }
}

/// The comprehensive history of payments for the purchase unit.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PaymentCollection {
    /// An array of authorized payments for a purchase unit. A purchase unit can have zero or more authorized payments.
    #[serde(default)]
    pub authorizations: Vec<Authorization>,
    /// An array of captured payments for a purchase unit. A purchase unit can have zero or more captured payments.
    #[serde(default)]
    pub captures: Vec<Capture>,
    /// An array of refunds for a purchase unit. A purchase unit can have zero or more refunds.
    #[serde(default)]
    pub refunds: Vec<Refund>,
}

payload! {
    without_new
    /// Represents either a full or partial order that the payer intends to purchase from the payee.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PurchaseUnit {
        optional:
        /// The API caller-provided external ID for the purchase unit. Required for multiple purchase units when you must update the order through PATCH.
        /// If you omit this value and the order contains only one purchase unit, PayPal sets this value to default.
        pub reference_id: String,
        /// The total order amount with an optional breakdown that provides details, such as the total item amount,
        /// total tax amount, shipping, handling, insurance, and discounts, if any.
        ///
        /// If you specify amount.breakdown, the amount equals item_total plus tax_total plus shipping plus handling plus insurance minus shipping_discount minus discount.
        ///
        /// Required in a request. PayPal leaves it out of some responses, such as that of a capture.
        ///
        /// The amount must be a positive number. For listed of supported currencies and decimal precision,
        /// see the PayPal REST APIs [Currency Codes](https://developer.paypal.com/docs/integration/direct/rest/currency-codes/).
        pub amount: Amount,
        /// The merchant who receives payment for this transaction.
        pub payee: Payee,
        /// Any additional payment instructions for PayPal Commerce Platform customers.
        /// Enables features for the PayPal Commerce Platform, such as delayed disbursement and collection of a platform fee.
        /// Applies during order creation for captured payments or during capture of authorized payments.
        pub payment_instruction: PaymentInstruction,
        /// The purchase description.
        pub description: String,
        /// The API caller-provided external ID. Used to reconcile client transactions with PayPal transactions.
        /// Appears in transaction and settlement reports but is not visible to the payer.
        pub custom_id: String,
        /// The API caller-provided external invoice number for this order.
        /// Appears in both the payer's transaction history and the emails that the payer receives.
        pub invoice_id: String,
        /// The PayPal-generated ID for the purchase unit.
        /// This ID appears in both the payer's transaction history and the emails that the payer receives.
        /// In addition, this ID is available in transaction and settlement reports that merchants and API callers can use to reconcile transactions.
        /// This ID is only available when an order is saved by calling v2/checkout/orders/id/save.
        pub id: String,
        /// The soft descriptor is the dynamic text used to construct the statement descriptor that appears on a payer's card statement.
        ///
        /// More info here: <https://developer.paypal.com/docs/api/orders/v2/#definition-purchase_unit_request>
        pub soft_descriptor: String,
        /// An array of items that the customer purchases from the merchant.
        pub items: Vec<Item>,
        /// The name and address of the person to whom to ship the items.
        pub shipping: ShippingDetail,
        /// The comprehensive history of payments for the purchase unit.
        pub payments: PaymentCollection,
    }
}

impl PurchaseUnit {
    /// Creates a new PurchaseUnit with the required properties.
    pub fn new(amount: impl IntoField<Amount>) -> Self {
        Self::default().amount(amount)
    }
}

/// The type of landing page to show on the PayPal site for customer checkout.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LandingPage {
    /// When the customer clicks PayPal Checkout, the customer is redirected to a page to log in to PayPal and approve the payment.
    Login,
    /// When the customer clicks PayPal Checkout, the customer is redirected to a page
    /// to enter credit or debit card and other relevant billing information required to complete the purchase.
    Billing,
    /// When the customer clicks PayPal Checkout, the customer is redirected to either a page to log in to PayPal and approve
    /// the payment or to a page to enter credit or debit card and other relevant billing information required to complete the purchase,
    /// depending on their previous interaction with PayPal.
    #[default]
    NoPreference,
    /// The page for paying without a PayPal account. Only for [PaypalExperienceContext].
    GuestCheckout,
}

/// The shipping preference
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ShippingPreference {
    /// Use the customer-provided shipping address on the PayPal site.
    #[default]
    GetFromFile,
    /// Redact the shipping address from the PayPal site. Recommended for digital goods.
    NoShipping,
    ///  Use the merchant-provided address. The customer cannot change this address on the PayPal site.
    SetProvidedAddress,
}

/// Configures a Continue or Pay Now checkout flow.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UserAction {
    /// After you redirect the customer to the PayPal payment page, a Continue button appears. Use this option when
    /// the final amount is not known when the checkout flow is initiated and you want to redirect the customer
    /// to the merchant page without processing the payment.
    #[default]
    Continue,
    /// After you redirect the customer to the PayPal payment page, a Pay Now button appears.
    /// Use this option when the final amount is known when the checkout is initiated and you want to
    /// process the payment immediately when the customer clicks Pay Now.
    PayNow,
}

/// The merchant-preferred payment sources.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PayeePreferred {
    /// Accepts any type of payment from the customer.
    #[default]
    Unrestricted,
    /// Accepts only immediate payment from the customer.
    /// For example, credit card, PayPal balance, or instant ACH.
    /// Ensures that at the time of capture, the payment does not have the `pending` status.
    ImmediatePaymentRequired,
}

payload! {
    /// A payment method.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PaymentMethod {
        optional:
        /// The customer-selected payment method on the merchant site.
        pub payer_selected: String,
        /// The merchant-preferred payment sources.
        pub payee_preferred: PayeePreferred,
    }
}

payload! {
    /// Customize the payer experience during the approval process for the payment with PayPal.
    ///
    /// PayPal has deprecated this in favor of [PaypalExperienceContext], which is part of the payment source.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct ApplicationContext {
        optional:
        /// The label that overrides the business name in the PayPal account on the PayPal site.
        pub brand_name: String,
        /// The BCP 47-formatted locale of pages that the PayPal payment experience shows. PayPal supports a five-character code.
        ///
        /// For example, da-DK, he-IL, id-ID, ja-JP, no-NO, pt-BR, ru-RU, sv-SE, th-TH, zh-CN, zh-HK, or zh-TW.
        pub locale: String,
        /// The type of landing page to show on the PayPal site for customer checkout
        pub landing_page: LandingPage,
        /// The shipping preference
        pub shipping_preference: ShippingPreference,
        /// Configures a Continue or Pay Now checkout flow.
        pub user_action: UserAction,
        /// The customer and merchant payment preferences.
        pub payment_method: PaymentMethod,
        /// The URL where the customer is redirected after the customer approves the payment.
        pub return_url: String,
        /// The URL where the customer is redirected after the customer cancels the payment.
        pub cancel_url: String,
    }
}

payload! {
    /// A order payload to be used when creating an order.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct OrderPayload {
        /// The intent to either capture payment immediately or authorize a payment for an order after order creation.
        pub intent: Intent,
        /// An array of purchase units. Each purchase unit establishes a contract between a payer and the payee.
        /// Each purchase unit represents either a full or partial order that the payer intends to purchase from the payee.
        pub purchase_units: Vec<PurchaseUnit>,
        optional:
        /// DEPRECATED. The customer who approves and pays for the order. The customer is also known as the payer.
        pub payer: Payer,
        /// Customize the payer experience during the approval process for the payment with PayPal.
        pub application_context: ApplicationContext,
        /// The payment source.
        pub payment_source: PaymentSource,
    }
}

/// The status of an order.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone, Copy)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum OrderStatus {
    /// The order was created with the specified context.
    Created,
    /// The order was saved and persisted. The order status continues to be in progress until a capture
    /// is made with final_capture = true for all purchase units within the order.
    Saved,
    /// The customer approved the payment through the PayPal wallet or another form of guest or unbranded payment. For example, a card, bank account, or so on.
    Approved,
    /// All purchase units in the order are voided.
    Voided,
    /// The payment was authorized or the authorized payment was captured for the order.
    Completed,
    /// The payer has to act, such as by approving the payment. See [Order::approval_url].
    PayerActionRequired,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// An order represents a payment between two or more parties.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Order {
    /// The date and time when the transaction occurred.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time when the transaction was last updated.
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The ID of the order.
    pub id: String,
    /// The payment source used to fund the payment.
    pub payment_source: Option<PaymentSourceResponse>,
    /// The intent to either capture payment immediately or authorize a payment for an order after order creation.
    pub intent: Option<Intent>,
    /// The customer who approves and pays for the order. The customer is also known as the payer.
    pub payer: Option<Payer>,
    /// An array of purchase units. Each purchase unit establishes a contract between a customer and merchant.
    /// Each purchase unit represents either a full or partial order that the customer intends to purchase from the merchant.
    pub purchase_units: Option<Vec<PurchaseUnit>>,
    /// The order status.
    pub status: OrderStatus,
    /// An array of request-related HATEOAS links. To complete payer approval, use the approve link to redirect the payer.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl Order {
    /// Returns the page where the buyer approves the payment, if the order still needs that.
    pub fn approval_url(&self) -> Option<&str> {
        approval_url(&self.links)
    }

    /// Returns the captured payments of every purchase unit. Their ids are what a refund needs.
    pub fn captures(&self) -> impl Iterator<Item = &Capture> {
        self.payments().flat_map(|payments| &payments.captures)
    }

    /// Returns the authorized payments of every purchase unit. Their ids are what a later capture needs.
    pub fn authorizations(&self) -> impl Iterator<Item = &Authorization> {
        self.payments().flat_map(|payments| &payments.authorizations)
    }

    fn payments(&self) -> impl Iterator<Item = &PaymentCollection> {
        self.purchase_units
            .iter()
            .flatten()
            .filter_map(|unit| unit.payments.as_ref())
    }
}

payload! {
    /// An invoice number.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct InvoiceNumber {
        /// The invoice number.
        pub invoice_number: String,
    }
}

/// How the items reach the buyer.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ShippingType {
    /// The items are shipped to the address.
    Shipping,
    /// The buyer picks the items up from the payee.
    PickupInPerson,
    /// The buyer picks the items up in a store.
    PickupInStore,
    /// The buyer picks the items up from a person.
    PickupFromPerson,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

impl IntoField<Amount> for Money {
    fn into_field(self) -> Amount {
        Amount::new(self.currency_code, self.value)
    }
}

impl OrderPayload {
    /// Creates an order for one amount, which is paid when you capture the order.
    pub fn capture(amount: impl IntoField<Amount>) -> Self {
        Self::new(Intent::Capture, [PurchaseUnit::new(amount)])
    }

    /// Creates an order for one amount, which is set aside when you authorize the order and paid when you capture it.
    pub fn authorize(amount: impl IntoField<Amount>) -> Self {
        Self::new(Intent::Authorize, [PurchaseUnit::new(amount)])
    }

    /// Has the buyer pay on PayPal's page and then return to your site.
    pub fn paypal(self, return_url: impl IntoField<String>, cancel_url: impl IntoField<String>) -> Self {
        self.payment_source(PaymentSource::from_paypal(return_url, cancel_url))
    }
}

payload! {
    /// How to pay for an order that the buyer did not approve on PayPal's page.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct OrderPayment {
        optional:
        /// The payment source.
        pub payment_source: PaymentSource,
    }
}

payload! {
    /// The shipment of an order.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct OrderTrackerPayload {
        /// The id of the captured payment.
        pub capture_id: String,
        /// The tracking number.
        pub tracking_number: String,
        /// The [carrier](https://developer.paypal.com/docs/tracking/reference/carriers/), such as `ES_CORREOS` or `OTHER`.
        pub carrier: String,
        optional:
        /// The name of the carrier, if the carrier is `OTHER`.
        pub carrier_name_other: String,
        /// Whether PayPal sends the buyer an email.
        pub notify_payer: bool,
        /// The shipped items.
        pub items: Vec<TrackedItem>,
    }
}

payload! {
    /// A shipped item.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct TrackedItem {
        optional:
        /// The name.
        pub name: String,
        /// The quantity.
        pub quantity: String,
        /// The stock keeping unit.
        pub sku: String,
        /// The page of the item.
        pub url: String,
        /// The image of the item.
        pub image_url: String,
    }
}

/// The shipment of an order.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OrderTracker {
    /// The id of the shipment.
    pub id: String,
    /// The status: `SHIPPED` or `CANCELLED`.
    pub status: Option<String>,
    /// The shipped items.
    #[serde(default)]
    pub items: Vec<TrackedItem>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}
