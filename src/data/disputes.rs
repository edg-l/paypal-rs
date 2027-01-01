//! Paypal object definitions used by the disputes api.

use crate::payload::{IntoField, payload};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::common::{Address, LinkDescription, Money};

payload! {
    /// Selects the disputes to list. They are sorted by their creation, the newest first.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct DisputeQuery {
        optional:
        /// Returns only the disputes created after this. Not together with a transaction id.
        pub start_time: chrono::DateTime<chrono::Utc> => "crate::payload::date::milliseconds",
        /// Returns only the disputes about this transaction.
        pub disputed_transaction_id: String,
        /// Returns only the disputes in this state.
        pub dispute_state: DisputeState,
        /// Returns only the disputes changed after this.
        pub update_time_after: chrono::DateTime<chrono::Utc> => "crate::payload::date::milliseconds",
        /// Returns only the disputes changed before this.
        pub update_time_before: chrono::DateTime<chrono::Utc> => "crate::payload::date::milliseconds",
        /// The number of items on a page, up to 50.
        pub page_size: u32,
        /// The token of the page, from [DisputeList::next_page_token].
        pub next_page_token: String,
    }
}

/// A page of disputes.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DisputeList {
    /// The disputes. They lack some details.
    #[serde(default)]
    pub items: Vec<Dispute>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

impl DisputeList {
    /// Returns the token of the next page, if there is one.
    pub fn next_page_token(&self) -> Option<String> {
        let next = self.links.iter().find(|link| link.rel.as_deref() == Some("next"))?;
        let url = reqwest::Url::parse(&next.href).ok()?;
        let token = url.query_pairs().find(|(name, _)| name == "next_page_token")?.1;
        Some(token.into_owned())
    }
}

/// A complaint of a buyer about a payment.
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Dispute {
    /// The id of the dispute.
    pub dispute_id: String,
    /// The status.
    pub status: Option<DisputeStatus>,
    /// Who has to act. Only in lists.
    pub dispute_state: Option<DisputeState>,
    /// The reason of the buyer.
    pub reason: Option<DisputeReason>,
    /// The disputed amount.
    pub dispute_amount: Option<Money>,
    /// The stage of the dispute.
    pub dispute_life_cycle_stage: Option<DisputeStage>,
    /// Where the dispute was opened.
    pub dispute_channel: Option<DisputeChannel>,
    /// The date and time of creation.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time of the last change.
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time until which you can respond.
    pub seller_response_due_date: Option<chrono::DateTime<chrono::Utc>>,
    /// The date and time until which the buyer can respond.
    pub buyer_response_due_date: Option<chrono::DateTime<chrono::Utc>>,
    /// The disputed payments.
    #[serde(default)]
    pub disputed_transactions: Vec<DisputedTransaction>,
    /// The reason code of the card network.
    pub external_reason_code: Option<String>,
    /// The messages between you and the buyer.
    #[serde(default)]
    pub messages: Vec<DisputeMessage>,
    /// The evidence, and the evidence that PayPal asks for.
    #[serde(default)]
    pub evidences: Vec<Evidence>,
    /// The offers so far.
    pub offer: Option<DisputeOffer>,
    /// What you can respond with.
    pub allowed_response_options: Option<ResponseOptions>,
    /// The outcome, once the dispute is resolved.
    pub dispute_outcome: Option<DisputeOutcome>,
    /// The decisions of PayPal.
    #[serde(default)]
    pub adjudications: Vec<Adjudication>,
    /// The money that moved because of the dispute.
    #[serde(default)]
    pub money_movements: Vec<MoneyMovement>,
    /// What can be refunded.
    pub refund_details: Option<RefundDetails>,
    /// The supporting information.
    #[serde(default)]
    pub supporting_info: Vec<SupportingInfo>,
    /// More details, which depend on the reason.
    pub extensions: Option<serde_json::Value>,
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

/// The status of a dispute.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DisputeStatus {
    /// The dispute is open.
    Open,
    /// The buyer has to respond.
    WaitingForBuyerResponse,
    /// You have to respond.
    WaitingForSellerResponse,
    /// PayPal is reviewing the dispute.
    UnderReview,
    /// The dispute is resolved.
    Resolved,
    /// Another status.
    Other,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Who has to act on a dispute.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DisputeState {
    /// You and the buyer talk to each other.
    OpenInquiries,
    /// You have to respond.
    RequiredAction,
    /// The buyer has to respond.
    RequiredOtherPartyAction,
    /// PayPal is reviewing the dispute.
    UnderPaypalReview,
    /// You can appeal the decision.
    Appealable,
    /// The dispute is resolved.
    Resolved,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The reason of a dispute.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DisputeReason {
    /// The items did not arrive.
    MerchandiseOrServiceNotReceived,
    /// The items are not as described.
    MerchandiseOrServiceNotAsDescribed,
    /// The buyer did not authorize the payment.
    Unauthorised,
    /// A refund did not arrive.
    CreditNotProcessed,
    /// The buyer paid twice.
    DuplicateTransaction,
    /// The amount is wrong.
    IncorrectAmount,
    /// The buyer paid in another way.
    PaymentByOtherMeans,
    /// The buyer paid for a cancelled subscription.
    CanceledRecurringBilling,
    /// There was a problem with the transfer.
    ProblemWithRemittance,
    /// Another reason.
    Other,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The stage of a dispute.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DisputeStage {
    /// You and the buyer try to find a solution.
    Inquiry,
    /// PayPal or the card issuer decides.
    Chargeback,
    /// The first appeal.
    PreArbitration,
    /// The second appeal.
    Arbitration,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Where a dispute was opened.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum DisputeChannel {
    /// At PayPal.
    Internal,
    /// At the card issuer or bank.
    External,
    /// By an alert of the card network.
    Alert,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// A disputed payment.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DisputedTransaction {
    /// The id of the captured payment.
    pub seller_transaction_id: Option<String>,
    /// The id that the buyer sees.
    pub buyer_transaction_id: Option<String>,
    /// The id of the reference.
    pub reference_id: Option<String>,
    /// The date and time of the payment.
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The status of the payment.
    pub transaction_status: Option<String>,
    /// The amount of the payment.
    pub gross_amount: Option<Money>,
    /// Your own invoice number.
    pub invoice_number: Option<String>,
    /// Your own id.
    pub custom: Option<String>,
    /// The buyer.
    pub buyer: Option<DisputeParty>,
    /// The seller.
    pub seller: Option<DisputeParty>,
}

/// The buyer or the seller of a disputed payment.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DisputeParty {
    /// The name.
    pub name: Option<String>,
    /// The email address.
    pub email: Option<String>,
    /// The id of the account.
    pub merchant_id: Option<String>,
}

/// A message about a dispute.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DisputeMessage {
    /// The author: `BUYER`, `SELLER` or `ARBITER`.
    pub posted_by: Option<String>,
    /// The date and time.
    pub time_posted: Option<chrono::DateTime<chrono::Utc>>,
    /// The text.
    pub content: Option<String>,
    /// The documents.
    #[serde(default)]
    pub documents: Vec<DisputeDocument>,
}

/// A document of a dispute.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DisputeDocument {
    /// The file name.
    pub name: Option<String>,
    /// The address of the file.
    pub url: Option<String>,
}

payload! {
    /// Evidence for your side of a dispute.
    ///
    /// PayPal does not document how to upload a file, so this crate does not do it. Use the resolution center for that.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct Evidence {
        optional:
        /// The [type](https://developer.paypal.com/docs/api/customer-disputes/v1/), such as `PROOF_OF_FULFILLMENT`.
        pub evidence_type: String,
        /// The tracking numbers or refunds.
        pub evidence_info: EvidenceInfo,
        /// An explanation.
        pub notes: String,
        /// Who has to provide or provided it, such as `REQUESTED_FROM_SELLER`. Set by PayPal.
        pub source: String,
        /// The documents. Set by PayPal.
        pub documents: Vec<DisputeDocument>,
        /// The date and time. Set by PayPal.
        pub date: chrono::DateTime<chrono::Utc>,
        /// The id of the item.
        pub item_id: String,
    }
}

impl Evidence {
    /// Proves that the items were shipped.
    pub fn shipped(carrier_name: impl IntoField<String>, tracking_number: impl IntoField<String>) -> Self {
        let tracking = TrackingInfo::new(carrier_name, tracking_number);
        Self::new()
            .evidence_type("PROOF_OF_FULFILLMENT")
            .evidence_info(EvidenceInfo::new().tracking_info([tracking]))
    }

    /// Proves that the buyer was refunded.
    pub fn refunded(refund_id: impl IntoField<String>) -> Self {
        Self::new()
            .evidence_type("PROOF_OF_REFUND")
            .evidence_info(EvidenceInfo::new().refund_ids([refund_id.into_field()]))
    }

    /// Explains your side in your own words.
    pub fn explained(notes: impl IntoField<String>) -> Self {
        Self::new().evidence_type("OTHER").notes(notes)
    }
}

payload! {
    /// Tracking numbers or refunds that prove your side.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct EvidenceInfo {
        optional:
        /// The shipments.
        pub tracking_info: Vec<TrackingInfo>,
        /// The ids of the refunds.
        pub refund_ids: Vec<String>,
    }
}

payload! {
    /// A shipment that proves your side.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct TrackingInfo {
        /// The carrier, such as `DHL` or `OTHER`.
        pub carrier_name: String,
        /// The tracking number.
        pub tracking_number: String,
        optional:
        /// The name of the carrier, if the carrier is `OTHER`.
        pub carrier_name_other: String,
        /// The page where the shipment can be followed.
        pub tracking_url: String,
    }
}

payload! {
    /// The evidence to provide.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct EvidencePayload {
        /// The evidence.
        pub evidences: Vec<Evidence>,
        optional:
        /// The address to return the items to.
        pub return_shipping_address: Address,
    }
}

/// The offers to settle a dispute.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DisputeOffer {
    /// What the buyer asks for.
    pub buyer_requested_amount: Option<Money>,
    /// What you offered.
    pub seller_offered_amount: Option<Money>,
    /// The kind of offer.
    pub offer_type: Option<OfferType>,
    /// The offers and responses so far.
    #[serde(default)]
    pub history: Vec<OfferEvent>,
}

/// An offer, or a response to one.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct OfferEvent {
    /// The date and time.
    pub offer_time: Option<chrono::DateTime<chrono::Utc>>,
    /// Who did it: `BUYER` or `SELLER`.
    pub actor: Option<String>,
    /// What they did: `PROPOSED`, `ACCEPTED` or `DENIED`.
    pub event_type: Option<String>,
    /// The kind of offer.
    pub offer_type: Option<OfferType>,
    /// The amount.
    pub offer_amount: Option<Money>,
    /// The notes.
    pub notes: Option<String>,
    /// The stage of the dispute.
    pub dispute_life_cycle_stage: Option<DisputeStage>,
}

/// The kind of offer to settle a dispute.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum OfferType {
    /// A refund, without a return.
    Refund,
    /// A refund after the items are returned.
    RefundWithReturn,
    /// A refund and a replacement.
    RefundWithReplacement,
    /// A replacement, without a refund.
    ReplacementWithoutRefund,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// An offer to the buyer.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct OfferPayload {
        /// The kind of offer.
        pub offer_type: OfferType,
        /// A note to the buyer.
        pub note: String,
        optional:
        /// The amount to refund.
        pub offer_amount: Money,
        /// The address to return the items to.
        pub return_shipping_address: Address,
        /// Your own invoice number.
        pub invoice_id: String,
    }
}

/// What you can respond to a dispute with.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct ResponseOptions {
    /// The offers that you can make.
    pub make_offer: Option<OfferOptions>,
    /// The ways to accept the claim.
    pub accept_claim: Option<ClaimOptions>,
    /// The ways to acknowledge a return.
    pub acknowledge_return_item: Option<ReturnOptions>,
}

/// The offers that you can make.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct OfferOptions {
    /// The kinds of offers.
    #[serde(default)]
    pub offer_types: Vec<OfferType>,
}

/// The ways to accept a claim.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct ClaimOptions {
    /// The kinds of refunds.
    #[serde(default)]
    pub accept_claim_types: Vec<ClaimType>,
}

/// The ways to acknowledge a return.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct ReturnOptions {
    /// The conditions of the returned items.
    #[serde(default)]
    pub acknowledgement_types: Vec<ReturnCondition>,
}

/// The kind of refund for an accepted claim.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ClaimType {
    /// A full refund.
    Refund,
    /// A full refund after the items are returned.
    RefundWithReturn,
    /// A part of the amount.
    PartialRefund,
    /// A full refund after the items are returned with your label.
    RefundWithReturnShipmentLabel,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// The condition of returned items.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ReturnCondition {
    /// The items arrived.
    ItemReceived,
    /// The items did not arrive.
    ItemNotReceived,
    /// The items are damaged.
    Damaged,
    /// The package is empty or has other items.
    EmptyPackageOrDifferent,
    /// Some items are missing.
    MissingItems,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// The details of accepting a claim. PayPal refunds the buyer from your account.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct ClaimPayload {
        /// A note about why you accept the claim.
        pub note: String,
        optional:
        /// The kind of refund. The default is a full refund.
        pub accept_claim_type: ClaimType,
        /// The reason, such as `DID_NOT_SHIP_ITEM`.
        pub accept_claim_reason: String,
        /// The amount of a partial refund.
        pub refund_amount: Money,
        /// The address to return the items to.
        pub return_shipping_address: Address,
        /// Your own invoice number.
        pub invoice_id: String,
    }
}

payload! {
    /// The details of a return.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct ReturnPayload {
        optional:
        /// The condition of the returned items.
        pub acknowledgement_type: ReturnCondition,
        /// A note.
        pub note: String,
        /// The evidence, if something is wrong with the return.
        pub evidences: Vec<Evidence>,
    }
}

payload! {
    /// A message to the buyer.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct MessagePayload {
        /// The text.
        pub message: String,
    }
}

payload! {
    /// Information that supports your side.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct SupportingInfoPayload {
        /// The information.
        pub notes: String,
    }
}

payload! {
    /// Why you deny an offer.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct DenialPayload {
        /// The reason.
        pub note: String,
    }
}

payload! {
    /// An optional note.
    #[derive(Debug, Default, Serialize, Deserialize, Clone)]
    pub struct NotePayload {
        optional:
        /// The note.
        pub note: String,
    }
}

impl IntoField<MessagePayload> for &str {
    fn into_field(self) -> MessagePayload {
        MessagePayload::new(self)
    }
}

impl IntoField<SupportingInfoPayload> for &str {
    fn into_field(self) -> SupportingInfoPayload {
        SupportingInfoPayload::new(self)
    }
}

impl IntoField<DenialPayload> for &str {
    fn into_field(self) -> DenialPayload {
        DenialPayload::new(self)
    }
}

impl<const N: usize> IntoField<EvidencePayload> for [Evidence; N] {
    fn into_field(self) -> EvidencePayload {
        EvidencePayload::new(self)
    }
}

/// The outcome of a dispute.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DisputeOutcome {
    /// Who the dispute was decided for.
    pub outcome_code: Option<OutcomeCode>,
    /// The reason.
    pub outcome_reason: Option<String>,
    /// The amount that was refunded to the buyer.
    pub amount_refunded: Option<Money>,
}

/// Who a dispute was decided for.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum OutcomeCode {
    /// The buyer won.
    ResolvedBuyerFavour,
    /// You won.
    ResolvedSellerFavour,
    /// PayPal paid, and you keep the money.
    ResolvedWithPayout,
    /// The buyer cancelled the dispute.
    CanceledByBuyer,
    /// You accepted the claim.
    Accepted,
    /// PayPal denied the dispute.
    Denied,
    /// There is no outcome.
    None,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

/// A decision of PayPal.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Adjudication {
    /// The decision, such as `PAYOUT_TO_SELLER`.
    #[serde(rename = "type")]
    pub adjudication_type: Option<String>,
    /// The date and time.
    pub adjudication_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The reason.
    pub reason: Option<String>,
    /// The stage of the dispute.
    pub dispute_life_cycle_stage: Option<DisputeStage>,
}

/// Money that moved because of a dispute.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct MoneyMovement {
    /// Whose money it is: `SELLER`, `BUYER` or `PAYMENT_PROCESSOR`.
    pub affected_party: Option<String>,
    /// The amount.
    pub amount: Option<Money>,
    /// The date and time.
    pub initiated_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The direction: `DEBIT` or `CREDIT`.
    #[serde(rename = "type")]
    pub movement_type: Option<String>,
    /// The reason, such as `CHARGEBACK_FEE`.
    pub reason: Option<String>,
}

/// What can be refunded.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct RefundDetails {
    /// The highest amount.
    pub allowed_refund_amount: Option<Money>,
}

/// Information that supports one side.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct SupportingInfo {
    /// The information.
    pub notes: Option<String>,
    /// The documents.
    #[serde(default)]
    pub documents: Vec<DisputeDocument>,
    /// Who provided it, such as `SUBMITTED_BY_SELLER`.
    pub source: Option<String>,
    /// The date and time.
    pub provided_time: Option<chrono::DateTime<chrono::Utc>>,
    /// The stage of the dispute.
    pub dispute_life_cycle_stage: Option<DisputeStage>,
}

/// What you can do next about a dispute.
#[skip_serializing_none]
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct DisputeAction {
    /// An array of related HATEOAS links.
    #[serde(default)]
    pub links: Vec<LinkDescription>,
}

payload! {
    /// The decision to simulate.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct AdjudicationPayload {
        /// Who wins.
        pub adjudication_outcome: AdjudicationOutcome,
    }
}

/// Who wins a simulated decision.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum AdjudicationOutcome {
    /// The buyer.
    BuyerFavor,
    /// The seller.
    SellerFavor,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}

payload! {
    /// The request for evidence to simulate.
    #[derive(Debug, Serialize, Deserialize, Clone)]
    pub struct EvidenceRequest {
        /// Who has to provide it.
        pub action: EvidenceRequestAction,
    }
}

/// Who has to provide evidence.
#[derive(Debug, Serialize, Deserialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum EvidenceRequestAction {
    /// The buyer.
    BuyerEvidence,
    /// The seller.
    SellerEvidence,
    /// A value that this crate does not know.
    #[serde(other)]
    Unknown,
}
