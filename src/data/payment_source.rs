//! The payment methods that fund an order, a subscription or a saved payment token.

use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::*;
use super::orders::{
    LandingPage, PayeePreferred, PayerName, Phone, PhoneNumber, ShippingPreference, TaxInfo, UserAction,
};

/// The payment method of an order. Set one of the fields.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct OrderPaymentSource {
    /// A credit or debit card.
    pub card: Option<PaymentCard>,
    /// The PayPal account of the buyer.
    pub paypal: Option<PaypalWallet>,
    /// The Venmo account of the buyer.
    pub venmo: Option<VenmoWallet>,
    /// Apple Pay.
    pub apple_pay: Option<ApplePay>,
    /// Google Pay.
    pub google_pay: Option<GooglePay>,
    /// Bancontact, in Belgium.
    pub bancontact: Option<LocalPayment>,
    /// BLIK, in Poland.
    pub blik: Option<LocalPayment>,
    /// eps, in Austria.
    pub eps: Option<LocalPayment>,
    /// iDEAL, in the Netherlands.
    pub ideal: Option<LocalPayment>,
    /// MyBank, in Italy.
    pub mybank: Option<LocalPayment>,
    /// Przelewy24, in Poland.
    pub p24: Option<LocalPayment>,
    /// Trustly, in several European countries.
    pub trustly: Option<LocalPayment>,
}

/// A payment card.
///
/// Handling card numbers yourself needs PCI compliance. PayPal's card fields avoid that.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct PaymentCard {
    /// The id of a saved payment method, from a [PaymentToken](super::vault::PaymentToken). Replaces the other details.
    pub vault_id: Option<String>,
    /// The card owner name.
    pub name: Option<String>,
    /// The card number.
    pub number: Option<String>,
    /// The expiry date, as `YYYY-MM`.
    pub expiry: Option<String>,
    /// The security code.
    pub security_code: Option<String>,
    /// The one-time token that PayPal's card fields made. Replaces the card details.
    pub single_use_token: Option<String>,
    /// The billing address.
    pub billing_address: Option<Address>,
    /// Options such as saving the payment method.
    pub attributes: Option<PaymentAttributes>,
    /// Details about a payment with a card that was saved earlier.
    pub stored_credential: Option<StoredCredential>,
    /// Where the buyer returns after a 3D Secure check.
    pub experience_context: Option<ReturnUrls>,
}

/// A transaction reference.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct TransactionReference {
    /// The transaction id.
    pub id: String,
    /// The transaction network, e.g "VISA"
    #[builder(default)]
    pub network: Option<String>,
}

/// Tells the card network that a card was saved earlier.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct StoredCredential {
    /// The payment initiator, e.g "MERCHANT"
    pub payment_initiator: String,
    /// The payment type, e.g "RECURRING"
    pub payment_type: String,
    /// The stored credential usage, e.g: SUBSEQUENT
    #[builder(default)]
    pub usage: Option<String>,
    /// The transaction that this one follows.
    #[builder(default)]
    pub previous_network_transaction_reference: Option<TransactionReference>,
}

/// Where the buyer returns from a page outside of your site.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct ReturnUrls {
    /// The page where the buyer returns after approving.
    pub return_url: Option<String>,
    /// The page where the buyer returns after cancelling.
    pub cancel_url: Option<String>,
}

/// A payment from a PayPal account.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct PaypalWallet {
    /// How the approval pages look and where they return to.
    pub experience_context: Option<PaypalExperienceContext>,
    /// The id of a saved payment method, from a [PaymentToken](super::vault::PaymentToken). Replaces the other details.
    pub vault_id: Option<String>,
    /// The email address of the account.
    pub email_address: Option<String>,
    /// The name of the buyer.
    pub name: Option<PayerName>,
    /// The phone number of the buyer.
    pub phone: Option<Phone>,
    /// The birth date of the buyer.
    pub birth_date: Option<chrono::NaiveDate>,
    /// The tax information of the buyer.
    pub tax_info: Option<TaxInfo>,
    /// The address of the buyer.
    pub address: Option<Address>,
    /// The id of an approved billing agreement.
    pub billing_agreement_id: Option<String>,
    /// Options such as saving the payment method.
    pub attributes: Option<PaymentAttributes>,
    /// Details about a payment with an account that was saved earlier.
    pub stored_credential: Option<PaypalStoredCredential>,
}

/// Customizes the approval pages of PayPal.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct PaypalExperienceContext {
    /// The page where the buyer returns after approving.
    pub return_url: Option<String>,
    /// The page where the buyer returns after cancelling.
    pub cancel_url: Option<String>,
    /// The name to show instead of the business name of the PayPal account.
    pub brand_name: Option<String>,
    /// The BCP 47-formatted locale of the PayPal pages, such as `es-ES`.
    pub locale: Option<String>,
    /// Whether the button says Continue or Pay Now.
    pub user_action: Option<UserAction>,
    /// The first page that the buyer sees.
    pub landing_page: Option<LandingPage>,
    /// Where the shipping address comes from.
    pub shipping_preference: Option<ShippingPreference>,
    /// Whether the buyer can change their contact information.
    pub contact_preference: Option<ContactPreference>,
    /// Whether to accept payment methods that do not pay immediately.
    pub payment_method_preference: Option<PayeePreferred>,
}

/// Whether the buyer can change their contact information.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ContactPreference {
    /// The contact information is not shown.
    NoContactInfo,
    /// The buyer can change the contact information.
    UpdateContactInfo,
    /// The contact information is shown but cannot be changed.
    RetainContactInfo,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Tells PayPal what a saved account is charged for.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct PaypalStoredCredential {
    /// The payment initiator, e.g "MERCHANT"
    pub payment_initiator: String,
    /// When the charges happen.
    #[builder(default)]
    pub charge_pattern: Option<UsagePattern>,
    /// The older name of `charge_pattern`.
    #[builder(default)]
    pub usage_pattern: Option<UsagePattern>,
    /// The stored credential usage, e.g: SUBSEQUENT
    #[builder(default)]
    pub usage: Option<String>,
}

/// A payment from a Venmo account.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct VenmoWallet {
    /// How the approval pages look.
    pub experience_context: Option<VenmoExperienceContext>,
    /// The id of a saved payment method, from a [PaymentToken](super::vault::PaymentToken). Replaces the other details.
    pub vault_id: Option<String>,
    /// The email address of the account.
    pub email_address: Option<String>,
    /// Options such as saving the payment method.
    pub attributes: Option<PaymentAttributes>,
}

/// Customizes the approval pages of Venmo.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct VenmoExperienceContext {
    /// The name to show instead of the business name of the PayPal account.
    pub brand_name: Option<String>,
    /// Where the shipping address comes from.
    pub shipping_preference: Option<ShippingPreference>,
    /// Whether the button says Continue or Pay Now.
    pub user_action: Option<UserAction>,
}

/// A payment with Apple Pay. PayPal's JavaScript SDK confirms it in the browser.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct ApplePay {
    /// The id of a saved payment method, from a [PaymentToken](super::vault::PaymentToken). Replaces the other details.
    pub vault_id: Option<String>,
    /// The Apple Pay transaction id.
    pub id: Option<String>,
    /// The full name of the buyer.
    pub name: Option<String>,
    /// The email address of the buyer.
    pub email_address: Option<String>,
    /// The phone number of the buyer.
    pub phone_number: Option<PhoneNumber>,
    /// Options such as saving the payment method.
    pub attributes: Option<PaymentAttributes>,
    /// Details about a payment with a card that was saved earlier.
    pub stored_credential: Option<StoredCredential>,
    /// Where the buyer returns after a check by the bank.
    pub experience_context: Option<ReturnUrls>,
}

/// A payment with Google Pay. PayPal's JavaScript SDK confirms it in the browser.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct GooglePay {
    /// The full name of the buyer.
    pub name: Option<String>,
    /// The email address of the buyer.
    pub email_address: Option<String>,
    /// The phone number of the buyer.
    pub phone_number: Option<InternationalPhone>,
    /// Where the buyer returns after a 3D Secure check.
    pub experience_context: Option<ReturnUrls>,
}

/// A payment through a local bank or payment scheme, which the buyer approves on its page.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct LocalPayment {
    /// The full name of the buyer.
    pub name: String,
    /// The two-letter country code of the buyer.
    pub country_code: String,
    /// The email address of the buyer. Required for Przelewy24 and Trustly.
    #[builder(default)]
    pub email: Option<String>,
    /// The bank identification code, for iDEAL.
    #[builder(default)]
    pub bic: Option<String>,
    /// How the approval pages look and where they return to.
    #[builder(default)]
    pub experience_context: Option<LocalExperienceContext>,
}

/// Customizes the approval of a local payment method.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct LocalExperienceContext {
    /// The page where the buyer returns after approving.
    pub return_url: Option<String>,
    /// The page where the buyer returns after cancelling.
    pub cancel_url: Option<String>,
    /// The name to show instead of the business name of the PayPal account.
    pub brand_name: Option<String>,
    /// The BCP 47-formatted locale of the PayPal pages, such as `es-ES`.
    pub locale: Option<String>,
    /// Where the shipping address comes from.
    pub shipping_preference: Option<ShippingPreference>,
}

/// Options for a payment method.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct PaymentAttributes {
    /// Saves the payment method for later payments.
    pub vault: Option<VaultInstruction>,
    /// The customer that the payment method is saved for.
    pub customer: Option<VaultCustomer>,
    /// How to verify the card. Only for cards.
    pub verification: Option<CardVerification>,
}

/// Saves a payment method when it is used for a payment.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct VaultInstruction {
    /// When to save the payment method.
    #[builder(default)]
    pub store_in_vault: StoreInVault,
    /// Who uses the saved payment method. Required for PayPal and Venmo.
    #[builder(default)]
    pub usage_type: Option<UsageType>,
    /// The kind of customer.
    #[builder(default)]
    pub customer_type: Option<CustomerType>,
    /// When later charges happen.
    #[builder(default)]
    pub usage_pattern: Option<UsagePattern>,
    /// What the saved payment method is for. Shown to the buyer.
    #[builder(default)]
    pub description: Option<String>,
    /// Whether to create another token when the same account was saved before.
    #[builder(default)]
    pub permit_multiple_payment_tokens: Option<bool>,
}

/// When to save a payment method.
#[derive(Debug, Default, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum StoreInVault {
    /// When the payment succeeds.
    #[default]
    OnSuccess,
}

/// Who uses a saved payment method.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum UsageType {
    /// One merchant.
    Merchant,
    /// A platform, for its merchants.
    Platform,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The kind of customer.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum CustomerType {
    /// A person.
    Consumer,
    /// A business.
    Business,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// When a saved payment method is charged.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum UsagePattern {
    /// The same amount at regular times, paid before delivery.
    RecurringPrepaid,
    /// The same amount at regular times, paid after delivery.
    RecurringPostpaid,
    /// When a limit is reached, paid before delivery.
    ThresholdPrepaid,
    /// When a limit is reached, paid after delivery.
    ThresholdPostpaid,
    /// Without a schedule, paid before delivery.
    UnscheduledPrepaid,
    /// Without a schedule, paid after delivery.
    UnscheduledPostpaid,
    /// A subscription, paid before delivery.
    SubscriptionPrepaid,
    /// A subscription, paid after delivery.
    SubscriptionPostpaid,
    /// In installments, paid before delivery.
    InstallmentPrepaid,
    /// In installments, paid after delivery.
    InstallmentPostpaid,
    /// Right away, for a single payment.
    Immediate,
    /// Later, for a single payment.
    Deferred,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// How to verify a card.
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct CardVerification {
    /// The method.
    pub method: VerificationMethod,
}

/// How to verify a card.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum VerificationMethod {
    /// Strong customer authentication where the law requires it.
    ScaWhenRequired,
    /// Strong customer authentication on every payment.
    ScaAlways,
    /// 3D Secure.
    #[serde(rename = "3D_SECURE")]
    ThreeDSecure,
    /// The address and the security code.
    AvsCvv,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The customer that owns a saved payment method.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct VaultCustomer {
    /// The id that PayPal gave the customer when a payment method was first saved.
    pub id: Option<String>,
    /// Your own id of the customer.
    pub merchant_customer_id: Option<String>,
}

/// The card brand or network.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum CardBrand {
    /// Visa card.
    Visa,
    /// Mastecard card.
    Mastercard,
    /// Discover card.
    Discover,
    /// American Express card.
    Amex,
    /// Solo debit card.
    Solo,
    /// Japan Credit Bureau card.
    #[serde(rename = "JCB")]
    JCB,
    /// Military Star card.
    Star,
    /// Delta Airlines card.
    Delta,
    /// Switch credit card.
    Switch,
    /// Maestro credit card.
    Maestro,
    /// Carte Bancaire (CB) credit card.
    CbNationale,
    /// Configoga credit card.
    Configoga,
    /// Confidis credit card.
    Confidis,
    /// Visa Electron credit card.
    Electron,
    /// Cetelem credit card.
    Cetelem,
    /// China union pay credit card.
    ChinaUnionPay,
    /// Diners Club card.
    Diners,
    /// Elo card.
    Elo,
    /// Hiper card.
    Hiper,
    /// Hipercard card.
    Hipercard,
    /// RuPay card.
    Rupay,
    /// GE Capital card.
    Ge,
    /// Synchrony card.
    Synchrony,
    /// EFTPOS card.
    Eftpos,
    /// Carte Bancaire card.
    CarteBancaire,
    /// Star Access card.
    StarAccess,
    /// Pulse card.
    Pulse,
    /// NYCE card.
    Nyce,
    /// Accel card.
    Accel,
    /// A card brand that this crate does not know.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Clone, Copy)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[allow(missing_docs)]
pub enum CardType {
    Credit,
    Debit,
    Prepaid,
    Store,
    #[serde(other)]
    Unknown,
}

/// The payment method that was used.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct PaymentSourceResponse {
    /// A credit or debit card.
    pub card: Option<CardResponse>,
    /// A PayPal account.
    pub paypal: Option<PaypalPaymentSourceResponse>,
    /// A Venmo account.
    pub venmo: Option<VenmoResponse>,
    /// Apple Pay.
    pub apple_pay: Option<DeviceWalletResponse>,
    /// Google Pay.
    pub google_pay: Option<DeviceWalletResponse>,
    /// Bancontact, in Belgium.
    pub bancontact: Option<LocalPaymentResponse>,
    /// BLIK, in Poland.
    pub blik: Option<LocalPaymentResponse>,
    /// eps, in Austria.
    pub eps: Option<LocalPaymentResponse>,
    /// iDEAL, in the Netherlands.
    pub ideal: Option<LocalPaymentResponse>,
    /// MyBank, in Italy.
    pub mybank: Option<LocalPaymentResponse>,
    /// Przelewy24, in Poland.
    pub p24: Option<LocalPaymentResponse>,
    /// Trustly, in several European countries.
    pub trustly: Option<LocalPaymentResponse>,
}

/// The payment card that was used.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct CardResponse {
    /// The card owner name.
    pub name: Option<String>,
    /// The last digits of the payment card.
    pub last_digits: Option<String>,
    /// The card brand or network.
    pub brand: Option<CardBrand>,
    /// The payment card type.
    #[serde(rename = "type")]
    pub card_type: Option<CardType>,
    /// The expiry date, as `YYYY-MM`.
    pub expiry: Option<String>,
    /// The billing address.
    pub billing_address: Option<Address>,
    /// The result of 3D Secure.
    pub authentication_result: Option<AuthenticationResult>,
    /// The saved payment method, if it was to be saved.
    pub attributes: Option<AttributesResponse>,
}

/// The result of a 3D Secure check.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct AuthenticationResult {
    /// Whether the card issuer is liable for fraud.
    pub liability_shift: Option<LiabilityShift>,
    /// The details of the check.
    pub three_d_secure: Option<ThreeDSecureResult>,
}

/// Whether the card issuer is liable for fraud.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum LiabilityShift {
    /// The merchant is liable.
    No,
    /// The liability might move to the card issuer.
    Possible,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The details of a 3D Secure check.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct ThreeDSecureResult {
    /// The outcome, such as `Y` for success or `N` for failure.
    pub authentication_status: Option<String>,
    /// Whether the card takes part in 3D Secure: `Y`, `N`, `U` or `B`.
    pub enrollment_status: Option<String>,
}

/// The PayPal account that was used.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct PaypalPaymentSourceResponse {
    /// The name of the payer.
    pub name: Option<PayerName>,
    /// The email address of the payer.
    pub email_address: Option<String>,
    /// The account id of the payer.
    pub account_id: Option<String>,
    /// The account id of the payer, in responses about saved payment methods.
    pub payer_id: Option<String>,
    /// Whether the account is verified.
    pub account_status: Option<AccountStatus>,
    /// The phone number of the buyer.
    pub phone_number: Option<InternationalPhone>,
    /// The address of the payer.
    pub address: Option<Address>,
    /// The saved payment method, if it was to be saved.
    pub attributes: Option<AttributesResponse>,
}

/// Whether a PayPal account is verified.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum AccountStatus {
    /// The account is verified.
    Verified,
    /// The account is not verified.
    Unverified,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The Venmo account that was used.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct VenmoResponse {
    /// The Venmo user name.
    pub user_name: Option<String>,
    /// The name of the payer.
    pub name: Option<PayerName>,
    /// The email address of the payer.
    pub email_address: Option<String>,
    /// The account id of the payer.
    pub account_id: Option<String>,
    /// The account id of the payer, in responses about saved payment methods.
    pub payer_id: Option<String>,
    /// The phone number of the buyer.
    pub phone_number: Option<InternationalPhone>,
    /// The address of the payer.
    pub address: Option<Address>,
    /// The saved payment method, if it was to be saved.
    pub attributes: Option<AttributesResponse>,
}

/// The Apple Pay or Google Pay wallet that was used.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DeviceWalletResponse {
    /// The transaction id of Apple Pay.
    pub id: Option<String>,
    /// The full name of the buyer.
    pub name: Option<String>,
    /// The email address of the buyer.
    pub email_address: Option<String>,
    /// The phone number of the buyer.
    pub phone_number: Option<InternationalPhone>,
    /// The card in the wallet.
    pub card: Option<CardResponse>,
    /// The saved payment method, if it was to be saved.
    pub attributes: Option<AttributesResponse>,
}

/// The local payment method that was used.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct LocalPaymentResponse {
    /// The full name of the buyer.
    pub name: Option<String>,
    /// The two-letter country code of the buyer.
    pub country_code: Option<String>,
    /// The email address of the buyer.
    pub email: Option<String>,
    /// The bank identification code.
    pub bic: Option<String>,
    /// The last characters of the bank account number.
    pub iban_last_chars: Option<String>,
    /// The last digits of the card, for Bancontact.
    pub card_last_digits: Option<String>,
}

/// What came of the options for a payment method.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct AttributesResponse {
    /// The saved payment method.
    pub vault: Option<VaultResponse>,
}

/// A payment method that was saved with a payment.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VaultResponse {
    /// The id to pay with, as the `vault_id` of a payment source. Missing until the status is [VaultStatus::Vaulted].
    pub id: Option<String>,
    /// Whether the payment method is saved yet.
    pub status: Option<VaultStatus>,
    /// The customer that owns the payment method.
    pub customer: Option<VaultCustomer>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// Whether a payment method is saved yet.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum VaultStatus {
    /// The payment method is saved.
    Vaulted,
    /// The payment method will be saved.
    Created,
    /// The buyer approved saving the payment method. A webhook tells when it is saved.
    Approved,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}
