//! Paypal object definitions used by the subscriptions api.

use crate::payload::{IntoField, payload};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::{LinkDescription, Money, approval_url};
use super::orders::{PayerName, PaymentMethod, Phone, ShippingDetail, ShippingPreference};
use super::payment::CaptureStatus;
use super::payment_source::{CardResponse, PaymentCard};

payload! {
    /// A plan to create.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PlanPayload {
        /// The id of the product.
        pub product_id: String,
        /// The name of the plan.
        pub name: String,
        /// The trial and regular billing cycles. A plan has at most two trial cycles and one regular cycle.
        pub billing_cycles: Vec<BillingCycle>,
        default:
        /// What happens around payments.
        pub payment_preferences: PaymentPreferences,
        optional:
        /// The first status: [PlanStatus::Created] or [PlanStatus::Active], which is the default.
        pub status: PlanStatus,
        /// The description of the plan.
        pub description: String,
        /// The tax.
        pub taxes: Taxes,
        /// Whether a subscription can have a quantity.
        pub quantity_supported: bool,
    }
}

/// A plan, which says how much a subscription costs and when it is paid.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Plan {
    /// The id of the plan.
    pub id: String,
    /// The id of the product.
    pub product_id: Option<String>,
    /// The name of the plan.
    pub name: Option<String>,
    /// The status.
    pub status: Option<PlanStatus>,
    /// The trial and regular billing cycles.
    #[serde(default)]
    pub billing_cycles: Vec<BillingCycle>,
    /// The description of the plan.
    pub description: Option<String>,
    /// What happens around payments.
    pub payment_preferences: Option<PaymentPreferences>,
    /// The tax.
    pub taxes: Option<Taxes>,
    /// Whether a subscription can have a quantity.
    pub quantity_supported: Option<bool>,
    /// The date and time of creation.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time of the last update.
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// The status of a plan.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PlanStatus {
    /// The plan was created. It cannot have subscriptions yet.
    Created,
    /// The plan is inactive.
    Inactive,
    /// The plan is active. Only active plans can have new subscriptions.
    Active,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// A page of plans.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlanList {
    /// The plans.
    #[serde(default)]
    pub plans: Vec<Plan>,
    /// The total number of items. Returned only when the query asks for it.
    pub total_items: Option<i64>,
    /// The total number of pages. Returned only when the query asks for it.
    pub total_pages: Option<i64>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

payload! {
    /// Selects which plans to list.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PlanQuery {
        optional:
        /// Lists only the plans of this product.
        pub product_id: String,
        /// The number of items on a page.
        pub page_size: u32,
        /// The number of the page, starting at 1.
        pub page: u32,
        /// Whether to return the total number of items and pages.
        pub total_required: bool,
    }
}

payload! {
    /// A period of a plan that repeats at a fixed interval.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct BillingCycle {
        /// How often this cycle is billed.
        pub frequency: Frequency,
        /// Whether this is a trial.
        pub tenure_type: TenureType,
        /// The order in which this cycle runs, starting at 1.
        pub sequence: u32,
        optional:
        /// The price. Omit it for a free trial.
        pub pricing_scheme: PricingScheme,
        /// How often this cycle repeats. 0 means without end, for a regular cycle. The default is 1.
        pub total_cycles: u32,
    }
}

/// Whether a billing cycle is a trial.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum TenureType {
    /// A regular billing cycle.
    Regular,
    /// A trial billing cycle.
    Trial,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// How often a cycle is billed.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct Frequency {
        /// The unit of the interval.
        pub interval_unit: IntervalUnit,
        optional:
        /// The number of units between two bills. The default is 1.
        pub interval_count: u32,
    }
}

/// The unit of a billing interval.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum IntervalUnit {
    /// Days, up to 365.
    Day,
    /// Weeks, up to 52.
    Week,
    /// Months, up to 12.
    Month,
    /// Years, up to 1.
    Year,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// The price of a billing cycle.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PricingScheme {
        optional:
        /// The price of each bill.
        pub fixed_price: Money,
        /// How tiers apply to the quantity.
        pub pricing_model: PricingModel,
        /// The prices for each range of quantities.
        pub tiers: Vec<PricingTier>,
        /// The version. Set by PayPal.
        pub version: u32,
        /// The date and time of creation. Set by PayPal.
        pub create_time: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
        /// The date and time of the last update. Set by PayPal.
        pub update_time: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
    }
}

/// How price tiers apply to the quantity.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum PricingModel {
    /// The tier of the total quantity sets the price of every unit.
    Volume,
    /// Each unit costs what the tier it falls in says.
    Tiered,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// The price for a range of quantities.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PricingTier {
        /// The first quantity of the tier.
        pub starting_quantity: String,
        /// The price.
        pub amount: Money,
        optional:
        /// The last quantity of the tier. Omit it for the last tier.
        pub ending_quantity: String,
    }
}

payload! {
    /// What happens around the payments of a subscription.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PaymentPreferences {
        optional:
        /// Whether to add an unpaid amount to the next bill. The default is `true`.
        pub auto_bill_outstanding: bool,
        /// The fee at the start.
        pub setup_fee: Money,
        /// What happens when the payment of the setup fee fails.
        pub setup_fee_failure_action: SetupFeeFailureAction,
        /// The number of failed payments after which the subscription is suspended. The default is 0, which never suspends it.
        pub payment_failure_threshold: u32,
    }
}

/// What happens when the payment of a setup fee fails.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SetupFeeFailureAction {
    /// The subscription starts anyway.
    Continue,
    /// The subscription is cancelled.
    Cancel,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// The tax on a plan.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct Taxes {
        optional:
        /// The tax percentage.
        pub percentage: String,
        /// Whether the price already includes the tax. The default is `true`.
        pub inclusive: bool,
    }
}

payload! {
    /// The new prices of a plan.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PricingUpdate {
        /// The new price of each billing cycle.
        pub pricing_schemes: Vec<PricingSchemeUpdate>,
    }
}

payload! {
    /// The new price of a billing cycle.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct PricingSchemeUpdate {
        /// The sequence of the billing cycle.
        pub billing_cycle_sequence: u32,
        /// The new price.
        pub pricing_scheme: PricingScheme,
    }
}

payload! {
    /// A subscription to create.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct SubscriptionPayload {
        /// The id of the plan.
        pub plan_id: String,
        optional:
        /// How the approval pages look and where they return to.
        pub application_context: SubscriptionContext,
        /// Who subscribes.
        pub subscriber: SubscriberPayload,
        /// The start. The default is now.
        pub start_time: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
        /// The quantity of the product.
        pub quantity: String,
        /// The shipping charges.
        pub shipping_amount: Money,
        /// Your own id of the subscription.
        pub custom_id: String,
        /// Replaces parts of the plan for this subscription.
        pub plan: PlanOverride,
    }
}

payload! {
    /// Customizes the approval of a subscription.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct SubscriptionContext {
        /// The page where the buyer returns after approving.
        pub return_url: String,
        /// The page where the buyer returns after cancelling.
        pub cancel_url: String,
        optional:
        /// The name to show instead of the business name of the PayPal account.
        pub brand_name: String,
        /// The BCP 47-formatted locale of the PayPal pages, such as `es-ES`.
        pub locale: String,
        /// Where the shipping address comes from.
        pub shipping_preference: ShippingPreference,
        /// Whether the button says Continue or Subscribe Now.
        pub user_action: SubscriptionUserAction,
        /// Which payment methods to accept.
        pub payment_method: PaymentMethod,
    }
}

/// What the button on the approval page does.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SubscriptionUserAction {
    /// The buyer returns to your site, where you activate the subscription.
    Continue,
    /// PayPal activates the subscription right away.
    SubscribeNow,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// Who subscribes.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct SubscriberPayload {
        optional:
        /// The name.
        pub name: PayerName,
        /// The email address.
        pub email_address: String,
        /// The phone number.
        pub phone: Phone,
        /// The shipping address.
        pub shipping_address: ShippingDetail,
        /// The card, if the subscription is not paid from a PayPal account.
        pub payment_source: SubscriberCard,
    }
}

payload! {
    /// The card that pays for a subscription.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct SubscriberCard {
        optional:
        /// The card.
        pub card: PaymentCard,
    }
}

/// Who has a subscription.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Subscriber {
    /// The name.
    pub name: Option<PayerName>,
    /// The email address.
    pub email_address: Option<String>,
    /// The phone number.
    pub phone: Option<Phone>,
    /// The shipping address.
    pub shipping_address: Option<ShippingDetail>,
    /// The id of the PayPal account.
    pub payer_id: Option<String>,
    /// The card, if the subscription is not paid from a PayPal account.
    pub payment_source: Option<SubscriberCardResponse>,
}

/// The card that pays for a subscription.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct SubscriberCardResponse {
    /// The card.
    pub card: Option<CardResponse>,
}

payload! {
    /// Replaces parts of a plan for one subscription.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct PlanOverride {
        optional:
        /// The changed billing cycles.
        pub billing_cycles: Vec<BillingCycleOverride>,
        /// What happens around payments.
        pub payment_preferences: PaymentPreferences,
        /// The tax.
        pub taxes: Taxes,
    }
}

payload! {
    /// Replaces parts of a billing cycle for one subscription.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct BillingCycleOverride {
        /// The sequence of the billing cycle to change.
        pub sequence: u32,
        optional:
        /// The new price.
        pub pricing_scheme: PricingScheme,
        /// How often the cycle repeats.
        pub total_cycles: u32,
    }
}

/// A subscription.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Subscription {
    /// The id of the subscription.
    pub id: String,
    /// The status.
    pub status: SubscriptionStatus,
    /// The reason for the last status change.
    pub status_change_note: Option<String>,
    /// The date and time of the last status change.
    pub status_update_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The id of the plan.
    pub plan_id: Option<String>,
    /// Whether parts of the plan were replaced for this subscription.
    pub plan_overridden: Option<bool>,
    /// The start.
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The quantity of the product.
    pub quantity: Option<String>,
    /// The shipping charges.
    pub shipping_amount: Option<Money>,
    /// Who has the subscription.
    pub subscriber: Option<Subscriber>,
    /// The past and next payments.
    pub billing_info: Option<BillingInfo>,
    /// Your own id of the subscription.
    pub custom_id: Option<String>,
    /// The date and time of creation.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time of the last update.
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl Subscription {
    /// Returns the page where the buyer gives their approval, if it is still needed.
    pub fn approval_url(&self) -> Option<&str> {
        approval_url(&self.links)
    }
}

/// The status of a subscription.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SubscriptionStatus {
    /// The buyer has to approve the subscription. See [Subscription::approval_url].
    ApprovalPending,
    /// The buyer approved the subscription.
    Approved,
    /// The subscription is active.
    Active,
    /// The subscription is suspended.
    Suspended,
    /// The subscription is cancelled.
    Cancelled,
    /// The subscription has ended.
    Expired,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The past and next payments of a subscription.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BillingInfo {
    /// The unpaid amount.
    pub outstanding_balance: Option<Money>,
    /// How far each billing cycle is.
    #[serde(default)]
    pub cycle_executions: Vec<CycleExecution>,
    /// The last payment.
    pub last_payment: Option<LastPayment>,
    /// The date and time of the next payment.
    pub next_billing_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time of the last payment to come.
    pub final_payment_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The number of failed payments in a row.
    pub failed_payments_count: Option<u32>,
    /// The last failed payment.
    pub last_failed_payment: Option<FailedPayment>,
}

/// How far a billing cycle is.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CycleExecution {
    /// Whether this is a trial.
    pub tenure_type: TenureType,
    /// The order in which this cycle runs.
    pub sequence: u32,
    /// How often the cycle was completed.
    pub cycles_completed: u32,
    /// How often the cycle will still repeat.
    pub cycles_remaining: Option<u32>,
    /// The version of the current price.
    pub current_pricing_scheme_version: Option<u32>,
    /// How often the cycle repeats. 0 means without end.
    pub total_cycles: Option<u32>,
}

/// The last payment of a subscription.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LastPayment {
    /// The amount.
    pub amount: Money,
    /// The date and time.
    pub time: chrono::DateTime<chrono::Utc>,
}

/// The last failed payment of a subscription.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FailedPayment {
    /// The amount.
    pub amount: Money,
    /// The date and time.
    pub time: chrono::DateTime<chrono::Utc>,
    /// The reason, such as `PAYER_CANNOT_PAY`.
    pub reason_code: Option<String>,
    /// The date and time of the next try.
    pub next_payment_retry_time: Option<chrono::DateTime<chrono::Utc>>,
}

payload! {
    /// Moves a subscription to another plan or quantity.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct SubscriptionRevision {
        optional:
        /// The id of the new plan.
        pub plan_id: String,
        /// The quantity of the product.
        pub quantity: String,
        /// The shipping charges.
        pub shipping_amount: Money,
        /// The shipping address.
        pub shipping_address: ShippingDetail,
        /// How the approval pages look and where they return to.
        pub application_context: SubscriptionContext,
        /// Replaces parts of the plan for this subscription.
        pub plan: PlanOverride,
    }
}

/// A subscription after a revision, which the buyer may have to approve.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RevisedSubscription {
    /// The id of the new plan.
    pub plan_id: Option<String>,
    /// Whether parts of the plan were replaced for this subscription.
    pub plan_overridden: Option<bool>,
    /// The quantity of the product.
    pub quantity: Option<String>,
    /// The shipping charges.
    pub shipping_amount: Option<Money>,
    /// The shipping address.
    pub shipping_address: Option<ShippingDetail>,
    /// The replaced parts of the plan.
    pub plan: Option<PlanOverride>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl RevisedSubscription {
    /// Returns the page where the buyer gives their approval, if it is still needed.
    pub fn approval_url(&self) -> Option<&str> {
        approval_url(&self.links)
    }
}

payload! {
    /// Why a subscription changes its status.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct SubscriptionReason {
        /// The reason.
        pub reason: String,
    }
}

payload! {
    /// Collects the unpaid amount of a subscription.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct SubscriptionCapture {
        /// The reason.
        pub note: String,
        /// The amount.
        pub amount: Money,
        default:
        /// What to collect.
        pub capture_type: SubscriptionCaptureType,
    }
}

/// What to collect from a subscriber.
#[derive(Debug, Default, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SubscriptionCaptureType {
    /// The unpaid amount.
    #[default]
    OutstandingBalance,
}

payload! {
    /// Selects the transactions in a period.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TransactionQuery {
        /// The start of the period.
        pub start_time: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
        /// The end of the period.
        pub end_time: chrono::DateTime<chrono::Utc> => "crate::payload::date::seconds",
    }
}

/// A payment of a subscription.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SubscriptionTransaction {
    /// The id of the transaction.
    pub id: String,
    /// The status.
    pub status: Option<CaptureStatus>,
    /// The amount.
    pub amount_with_breakdown: Option<TransactionAmount>,
    /// The name of the payer.
    pub payer_name: Option<PayerName>,
    /// The email address of the payer.
    pub payer_email: Option<String>,
    /// The date and time.
    pub time: Option<chrono::DateTime<chrono::Utc>>,
}

/// The amount of a transaction and its parts.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TransactionAmount {
    /// The full amount.
    pub gross_amount: Money,
    /// The total of the items.
    pub total_item_amount: Option<Money>,
    /// The fee of PayPal.
    pub fee_amount: Option<Money>,
    /// The shipping charges.
    pub shipping_amount: Option<Money>,
    /// The tax.
    pub tax_amount: Option<Money>,
    /// What remains after the fee.
    pub net_amount: Option<Money>,
}

/// The transactions of a subscription.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TransactionList {
    /// The transactions.
    #[serde(default)]
    pub transactions: Vec<SubscriptionTransaction>,
    /// The total number of items. Returned only when the query asks for it.
    pub total_items: Option<i64>,
    /// The total number of pages. Returned only when the query asks for it.
    pub total_pages: Option<i64>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl IntoField<SubscriptionReason> for &str {
    fn into_field(self) -> SubscriptionReason {
        SubscriptionReason::new(self)
    }
}

impl IntoField<SubscriptionReason> for String {
    fn into_field(self) -> SubscriptionReason {
        SubscriptionReason::new(self)
    }
}

impl BillingCycle {
    /// Bills the price every month until the subscription is cancelled.
    pub fn monthly(price: Money) -> Self {
        Self::regular(IntervalUnit::Month, price)
    }

    /// Bills the price every year until the subscription is cancelled.
    pub fn yearly(price: Money) -> Self {
        Self::regular(IntervalUnit::Year, price)
    }

    /// Is free for a number of days, weeks or months. Put it first, and give the next cycle the `sequence` 2.
    pub fn free_trial(unit: IntervalUnit, count: u32) -> Self {
        Self::new(Frequency::new(unit).interval_count(count), TenureType::Trial, 1).total_cycles(1)
    }

    fn regular(unit: IntervalUnit, price: Money) -> Self {
        Self::new(Frequency::new(unit), TenureType::Regular, 1)
            .pricing_scheme(PricingScheme::new().fixed_price(price))
            .total_cycles(0)
    }
}
