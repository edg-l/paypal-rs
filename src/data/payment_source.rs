//! The payment methods that fund an order, a subscription or a saved payment token.

use crate::payload::{payload, IntoField};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::*;
use super::orders::{
    LandingPage, PayeePreferred, PayerName, Phone, PhoneNumber, ShippingPreference, TaxInfo, UserAction,
};

payload! {
    /// The payment method of an order. Set one of the fields.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PaymentSource {
        optional:
        /// A credit or debit card.
        pub card: PaymentCard,
        /// The PayPal account of the buyer.
        pub paypal: PaypalWallet,
        /// The Venmo account of the buyer.
        pub venmo: VenmoWallet,
        /// Apple Pay.
        pub apple_pay: ApplePay,
        /// Google Pay.
        pub google_pay: GooglePay,
        /// Bancontact, in Belgium.
        pub bancontact: LocalPayment,
        /// BLIK, in Poland.
        pub blik: LocalPayment,
        /// eps, in Austria.
        pub eps: LocalPayment,
        /// iDEAL, in the Netherlands.
        pub ideal: LocalPayment,
        /// MyBank, in Italy.
        pub mybank: LocalPayment,
        /// Przelewy24, in Poland.
        pub p24: LocalPayment,
        /// Trustly, in several European countries.
        pub trustly: LocalPayment,
        /// A billing agreement.
        pub token: PaymentSourceToken,
    }
}

payload! {
    /// A payment card.
    ///
    /// Handling card numbers yourself needs PCI compliance. PayPal's card fields avoid that.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PaymentCard {
        optional:
        /// The id of a saved payment method, from a [PaymentToken](super::vault::PaymentToken). Replaces the other details.
        pub vault_id: String,
        /// The card owner name.
        pub name: String,
        /// The card number.
        pub number: String,
        /// The expiry date, as `YYYY-MM`.
        pub expiry: String,
        /// The security code.
        pub security_code: String,
        /// The one-time token that PayPal's card fields made. Replaces the card details.
        pub single_use_token: String,
        /// The billing address.
        pub billing_address: Address,
        /// Options such as saving the payment method.
        pub attributes: PaymentAttributes,
        /// Details about a payment with a card that was saved earlier.
        pub stored_credential: StoredCredential,
        /// Where the buyer returns after a 3D Secure check.
        pub experience_context: ReturnUrls,
    }
}

payload! {
    /// A transaction reference.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct TransactionReference {
        /// The transaction id.
        pub id: String,
        optional:
        /// The transaction network, e.g "VISA"
        pub network: String,
    }
}

payload! {
    /// Tells the card network that a card was saved earlier.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct StoredCredential {
        /// The payment initiator, e.g "MERCHANT"
        pub payment_initiator: String,
        /// The payment type, e.g "RECURRING"
        pub payment_type: String,
        optional:
        /// The stored credential usage, e.g: SUBSEQUENT
        pub usage: String,
        /// The transaction that this one follows.
        pub previous_network_transaction_reference: TransactionReference,
    }
}

payload! {
    /// Where the buyer returns from a page outside of your site.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct ReturnUrls {
        optional:
        /// The page where the buyer returns after approving.
        pub return_url: String,
        /// The page where the buyer returns after cancelling.
        pub cancel_url: String,
    }
}

payload! {
    /// A payment from a PayPal account.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PaypalWallet {
        optional:
        /// How the approval pages look and where they return to.
        pub experience_context: PaypalExperienceContext,
        /// The id of a saved payment method, from a [PaymentToken](super::vault::PaymentToken). Replaces the other details.
        pub vault_id: String,
        /// The email address of the account.
        pub email_address: String,
        /// The name of the buyer.
        pub name: PayerName,
        /// The phone number of the buyer.
        pub phone: Phone,
        /// The birth date of the buyer.
        pub birth_date: chrono::NaiveDate,
        /// The tax information of the buyer.
        pub tax_info: TaxInfo,
        /// The address of the buyer.
        pub address: Address,
        /// The id of an approved billing agreement.
        pub billing_agreement_id: String,
        /// Options such as saving the payment method.
        pub attributes: PaymentAttributes,
        /// Details about a payment with an account that was saved earlier.
        pub stored_credential: PaypalStoredCredential,
    }
}

payload! {
    /// Customizes the approval pages of PayPal.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PaypalExperienceContext {
        optional:
        /// The page where the buyer returns after approving.
        pub return_url: String,
        /// The page where the buyer returns after cancelling.
        pub cancel_url: String,
        /// The name to show instead of the business name of the PayPal account.
        pub brand_name: String,
        /// The BCP 47-formatted locale of the PayPal pages, such as `es-ES`.
        pub locale: String,
        /// Whether the button says Continue or Pay Now.
        pub user_action: UserAction,
        /// The first page that the buyer sees.
        pub landing_page: LandingPage,
        /// Where the shipping address comes from.
        pub shipping_preference: ShippingPreference,
        /// Whether the buyer can change their contact information.
        pub contact_preference: ContactPreference,
        /// Whether to accept payment methods that do not pay immediately.
        pub payment_method_preference: PayeePreferred,
    }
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

payload! {
    /// Tells PayPal what a saved account is charged for.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PaypalStoredCredential {
        /// The payment initiator, e.g "MERCHANT"
        pub payment_initiator: String,
        optional:
        /// When the charges happen.
        pub charge_pattern: UsagePattern,
        /// The older name of `charge_pattern`.
        pub usage_pattern: UsagePattern,
        /// The stored credential usage, e.g: SUBSEQUENT
        pub usage: String,
    }
}

payload! {
    /// A payment from a Venmo account.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct VenmoWallet {
        optional:
        /// How the approval pages look.
        pub experience_context: VenmoExperienceContext,
        /// The id of a saved payment method, from a [PaymentToken](super::vault::PaymentToken). Replaces the other details.
        pub vault_id: String,
        /// The email address of the account.
        pub email_address: String,
        /// Options such as saving the payment method.
        pub attributes: PaymentAttributes,
    }
}

payload! {
    /// Customizes the approval pages of Venmo.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct VenmoExperienceContext {
        optional:
        /// The name to show instead of the business name of the PayPal account.
        pub brand_name: String,
        /// Where the shipping address comes from.
        pub shipping_preference: ShippingPreference,
        /// Whether the button says Continue or Pay Now.
        pub user_action: UserAction,
    }
}

payload! {
    /// A payment with Apple Pay. PayPal's JavaScript SDK confirms it in the browser.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct ApplePay {
        optional:
        /// The id of a saved payment method, from a [PaymentToken](super::vault::PaymentToken). Replaces the other details.
        pub vault_id: String,
        /// The Apple Pay transaction id.
        pub id: String,
        /// The full name of the buyer.
        pub name: String,
        /// The email address of the buyer.
        pub email_address: String,
        /// The phone number of the buyer.
        pub phone_number: PhoneNumber,
        /// Options such as saving the payment method.
        pub attributes: PaymentAttributes,
        /// Details about a payment with a card that was saved earlier.
        pub stored_credential: StoredCredential,
        /// Where the buyer returns after a check by the bank.
        pub experience_context: ReturnUrls,
    }
}

payload! {
    /// A payment with Google Pay. PayPal's JavaScript SDK confirms it in the browser.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct GooglePay {
        optional:
        /// The full name of the buyer.
        pub name: String,
        /// The email address of the buyer.
        pub email_address: String,
        /// The phone number of the buyer.
        pub phone_number: InternationalPhone,
        /// Where the buyer returns after a 3D Secure check.
        pub experience_context: ReturnUrls,
    }
}

payload! {
    /// A payment through a local bank or payment scheme, which the buyer approves on its page.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct LocalPayment {
        /// The full name of the buyer.
        pub name: String,
        /// The two-letter country code of the buyer.
        pub country_code: String,
        optional:
        /// The email address of the buyer. Required for Przelewy24 and Trustly.
        pub email: String,
        /// The bank identification code, for iDEAL.
        pub bic: String,
        /// How the approval pages look and where they return to.
        pub experience_context: LocalExperienceContext,
    }
}

payload! {
    /// Customizes the approval of a local payment method.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct LocalExperienceContext {
        optional:
        /// The page where the buyer returns after approving.
        pub return_url: String,
        /// The page where the buyer returns after cancelling.
        pub cancel_url: String,
        /// The name to show instead of the business name of the PayPal account.
        pub brand_name: String,
        /// The BCP 47-formatted locale of the PayPal pages, such as `es-ES`.
        pub locale: String,
        /// Where the shipping address comes from.
        pub shipping_preference: ShippingPreference,
    }
}

payload! {
    /// Options for a payment method.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PaymentAttributes {
        optional:
        /// Saves the payment method for later payments.
        pub vault: VaultInstruction,
        /// The customer that the payment method is saved for.
        pub customer: VaultCustomer,
        /// How to verify the card. Only for cards.
        pub verification: CardVerification,
    }
}

payload! {
    /// Saves a payment method when it is used for a payment.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct VaultInstruction {
        default:
        /// When to save the payment method.
        pub store_in_vault: StoreInVault,
        optional:
        /// Who uses the saved payment method. Required for PayPal and Venmo.
        pub usage_type: UsageType,
        /// The kind of customer.
        pub customer_type: CustomerType,
        /// When later charges happen.
        pub usage_pattern: UsagePattern,
        /// What the saved payment method is for. Shown to the buyer.
        pub description: String,
        /// Whether to create another token when the same account was saved before.
        pub permit_multiple_payment_tokens: bool,
    }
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

payload! {
    /// How to verify a card.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct CardVerification {
        /// The method.
        pub method: VerificationMethod,
    }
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

payload! {
    /// The customer that owns a saved payment method.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct VaultCustomer {
        optional:
        /// The id that PayPal gave the customer when a payment method was first saved.
        pub id: String,
        /// Your own id of the customer.
        pub merchant_customer_id: String,
    }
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

payload! {
    /// Refers to a payment method that the buyer agreed to before.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PaymentSourceToken {
        /// The PayPal-generated ID for the token.
        pub id: String,
        /// The tokenization method that generated the ID. Can only be `BILLING_AGREEMENT`.
        pub token_type: String as "type",
    }
}

impl PaymentSource {
    /// Pays from the PayPal account of the buyer, who approves it on PayPal's page and then returns to your site.
    pub fn from_paypal(return_url: impl IntoField<String>, cancel_url: impl IntoField<String>) -> Self {
        let context = PaypalExperienceContext::new()
            .return_url(return_url)
            .cancel_url(cancel_url)
            .user_action(UserAction::PayNow);
        Self::new().paypal(PaypalWallet::new().experience_context(context))
    }

    /// Pays with a saved PayPal account, by the id of its [PaymentToken](super::vault::PaymentToken).
    pub fn from_saved_paypal(vault_id: impl IntoField<String>) -> Self {
        Self::new().paypal(PaypalWallet::new().vault_id(vault_id))
    }

    /// Pays with a saved card, by the id of its [PaymentToken](super::vault::PaymentToken).
    pub fn from_saved_card(vault_id: impl IntoField<String>) -> Self {
        Self::new().card(PaymentCard::new().vault_id(vault_id))
    }
}
