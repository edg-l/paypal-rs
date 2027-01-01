//! Paypal object definitions used by the payment method tokens api, which saves payment methods.

use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::{approval_url, Address, LinkDescription};
use super::orders::ShippingPreference;
use super::payment_source::*;

/// A payment method to save without a payment.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct SetupTokenPayload {
    /// The payment method.
    pub payment_source: SetupPaymentSource,
    /// The customer that owns the payment method.
    #[builder(default)]
    pub customer: Option<VaultCustomer>,
}

/// The payment method to save. Set one of the fields.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct SetupPaymentSource {
    /// A credit or debit card.
    pub card: Option<SetupCard>,
    /// A PayPal account.
    pub paypal: Option<SetupWallet>,
    /// A Venmo account.
    pub venmo: Option<SetupWallet>,
}

/// A card to save.
///
/// Leave out the number to have the buyer type it into PayPal's card fields.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct SetupCard {
    /// The card owner name.
    pub name: Option<String>,
    /// The card number.
    pub number: Option<String>,
    /// The expiry date, as `YYYY-MM`.
    pub expiry: Option<String>,
    /// The security code.
    pub security_code: Option<String>,
    /// The billing address.
    pub billing_address: Option<Address>,
    /// Whether to ask for strong customer authentication.
    pub verification_method: Option<VerificationMethod>,
    /// How the verification pages look and where they return to.
    pub experience_context: Option<SetupContext>,
}

/// A PayPal or Venmo account to save.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct SetupWallet {
    /// Who uses the saved account.
    pub usage_type: Option<UsageType>,
    /// The kind of customer.
    pub customer_type: Option<CustomerType>,
    /// When later charges happen.
    pub usage_pattern: Option<UsagePattern>,
    /// What the saved account is for. Shown to the buyer.
    pub description: Option<String>,
    /// Whether to create another token when the same account was saved before.
    pub permit_multiple_payment_tokens: Option<bool>,
    /// How the approval pages look and where they return to.
    pub experience_context: Option<SetupContext>,
}

/// Customizes the approval of saving a payment method.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct SetupContext {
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
    /// When the payment method is saved.
    pub vault_instruction: Option<SaveTrigger>,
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

/// A payment method to save.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct PaymentTokenPayload {
    /// The payment method.
    pub payment_source: TokenPaymentSource,
    /// The customer that owns the payment method.
    #[builder(default)]
    pub customer: Option<VaultCustomer>,
}

impl PaymentTokenPayload {
    /// Saves the payment method of an approved setup token.
    pub fn from_setup_token(setup_token_id: impl ToString) -> Self {
        Self {
            payment_source: TokenPaymentSource {
                token: Some(SetupTokenReference {
                    id: setup_token_id.to_string(),
                    token_type: SetupTokenType::SetupToken,
                }),
                card: None,
            },
            customer: None,
        }
    }
}

/// The payment method to save. Set one of the fields.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into), default)]
pub struct TokenPaymentSource {
    /// An approved setup token.
    pub token: Option<SetupTokenReference>,
    /// A card.
    pub card: Option<PaymentCard>,
}

/// Refers to a setup token.
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct SetupTokenReference {
    /// The id of the setup token.
    pub id: String,
    /// The kind of token.
    #[serde(rename = "type")]
    pub token_type: SetupTokenType,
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

/// Selects whose payment tokens to list.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone, Builder)]
#[builder(setter(strip_option, into))]
pub struct PaymentTokenQuery {
    /// The id that PayPal gave the customer.
    pub customer_id: String,
    /// The number of items on a page, up to 5.
    #[builder(default)]
    pub page_size: Option<u32>,
    /// The number of the page, starting at 1.
    #[builder(default)]
    pub page: Option<u32>,
    /// Whether to return the total number of items and pages.
    #[builder(default)]
    pub total_required: Option<bool>,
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
