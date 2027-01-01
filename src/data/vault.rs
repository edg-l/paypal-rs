//! Paypal object definitions used by the payment method tokens api, which saves payment methods.

use crate::payload::{payload, IntoField};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::{approval_url, Address, LinkDescription};
use super::orders::ShippingPreference;
use super::payment_source::*;

payload! {
    /// A payment method to save without a payment.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct SetupTokenPayload {
        /// The payment method.
        pub payment_source: SetupPaymentSource,
        optional:
        /// The customer that owns the payment method.
        pub customer: VaultCustomer,
    }
}

payload! {
    /// The payment method to save. Set one of the fields.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct SetupPaymentSource {
        optional:
        /// A credit or debit card.
        pub card: SetupCard,
        /// A PayPal account.
        pub paypal: SetupWallet,
        /// A Venmo account.
        pub venmo: SetupWallet,
    }
}

payload! {
    /// A card to save.
    ///
    /// Leave out the number to have the buyer type it into PayPal's card fields.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct SetupCard {
        optional:
        /// The card owner name.
        pub name: String,
        /// The card number.
        pub number: String,
        /// The expiry date, as `YYYY-MM`.
        pub expiry: String,
        /// The security code.
        pub security_code: String,
        /// The billing address.
        pub billing_address: Address,
        /// Whether to ask for strong customer authentication.
        pub verification_method: VerificationMethod,
        /// How the verification pages look and where they return to.
        pub experience_context: SetupContext,
    }
}

payload! {
    /// A PayPal or Venmo account to save.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct SetupWallet {
        optional:
        /// Who uses the saved account.
        pub usage_type: UsageType,
        /// The kind of customer.
        pub customer_type: CustomerType,
        /// When later charges happen.
        pub usage_pattern: UsagePattern,
        /// What the saved account is for. Shown to the buyer.
        pub description: String,
        /// Whether to create another token when the same account was saved before.
        pub permit_multiple_payment_tokens: bool,
        /// How the approval pages look and where they return to.
        pub experience_context: SetupContext,
    }
}

payload! {
    /// Customizes the approval of saving a payment method.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct SetupContext {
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
        /// When the payment method is saved.
        pub vault_instruction: SaveTrigger,
    }
}

/// When a payment method is saved.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SaveTrigger {
    /// When you create the payment token.
    OnCreatePaymentTokens,
    /// When the buyer approves it.
    OnPayerApproval,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// A payment method on its way to being saved. Turn it into a [PaymentToken] once it is approved.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SetupToken {
    /// The id of the setup token.
    pub id: String,
    /// The status.
    pub status: Option<SetupTokenStatus>,
    /// The customer that owns the payment method.
    pub customer: Option<VaultCustomer>,
    /// The payment method.
    pub payment_source: Option<PaymentSourceResponse>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl SetupToken {
    /// Returns the page where the buyer gives their approval, if it is still needed.
    pub fn approval_url(&self) -> Option<&str> {
        approval_url(&self.links)
    }
}

/// The status of a setup token.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SetupTokenStatus {
    /// The setup token was created.
    Created,
    /// The buyer has to approve it. See [SetupToken::approval_url].
    PayerActionRequired,
    /// The setup token is ready to become a payment token.
    Approved,
    /// The payment method is saved.
    Vaulted,
    /// The payment method is saved as a network token.
    Tokenized,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    without_new
    /// A payment method to save.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PaymentTokenPayload {
        /// The payment method.
        pub payment_source: TokenPaymentSource,
        optional:
        /// The customer that owns the payment method.
        pub customer: VaultCustomer,
    }
}

payload! {
    /// The payment method to save. Set one of the fields.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct TokenPaymentSource {
        optional:
        /// An approved setup token.
        pub token: SetupTokenReference,
        /// A card.
        pub card: PaymentCard,
    }
}

payload! {
    /// Refers to a setup token.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct SetupTokenReference {
        /// The id of the setup token.
        pub id: String,
        /// The kind of token.
        pub token_type: SetupTokenType as "type",
    }
}

/// The kind of token.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SetupTokenType {
    /// A setup token.
    SetupToken,
}

/// A saved payment method. Its id is the `vault_id` of a payment source.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PaymentToken {
    /// The id of the payment token.
    pub id: String,
    /// The customer that owns the payment method.
    pub customer: Option<VaultCustomer>,
    /// The payment method.
    pub payment_source: Option<PaymentSourceResponse>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

payload! {
    /// Selects whose payment tokens to list.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PaymentTokenQuery {
        /// The id that PayPal gave the customer.
        pub customer_id: String,
        optional:
        /// The number of items on a page, up to 5.
        pub page_size: u32,
        /// The number of the page, starting at 1.
        pub page: u32,
        /// Whether to return the total number of items and pages.
        pub total_required: bool,
    }
}

/// A page of payment tokens.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PaymentTokenList {
    /// The payment tokens.
    #[serde(default)]
    pub payment_tokens: Vec<PaymentToken>,
    /// The customer that owns the payment method.
    pub customer: Option<VaultCustomer>,
    /// The total number of items. Returned only when the query asks for it.
    pub total_items: Option<i64>,
    /// The total number of pages. Returned only when the query asks for it.
    pub total_pages: Option<i64>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl SetupTokenPayload {
    /// Saves a PayPal account after the buyer approved it on PayPal's page.
    pub fn paypal(return_url: impl IntoField<String>, cancel_url: impl IntoField<String>) -> Self {
        let context = SetupContext::new().return_url(return_url).cancel_url(cancel_url);
        let wallet = SetupWallet::new()
            .usage_type(UsageType::Merchant)
            .experience_context(context);
        Self::new(SetupPaymentSource::new().paypal(wallet))
    }
}

impl PaymentTokenPayload {
    /// Saves a card.
    pub fn from_card(card: PaymentCard) -> Self {
        Self {
            payment_source: TokenPaymentSource::new().card(card),
            customer: None,
        }
    }

    /// Saves the payment method of an approved setup token.
    pub fn from_setup_token(setup_token_id: impl IntoField<String>) -> Self {
        let token = SetupTokenReference::new(setup_token_id, SetupTokenType::SetupToken);
        Self {
            payment_source: TokenPaymentSource::new().token(token),
            customer: None,
        }
    }
}
