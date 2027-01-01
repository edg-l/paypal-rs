//! Respond to the complaints of buyers.
//!
//! Reference: <https://developer.paypal.com/docs/api/customer-disputes/v1/>

use crate::data::disputes::*;
use crate::endpoint::{PagedEndpoint, endpoint};

endpoint! {
    /// Lists disputes. The items lack some details of a dispute.
    GET "/v1/customer/disputes" => DisputeList,
    ListDisputes {
        default_query query: DisputeQuery,
    }
}

impl PagedEndpoint for ListDisputes {
    type Item = Dispute;

    fn first_page(mut self) -> Self {
        self.query.next_page_token = None;
        self
    }

    fn next_page(mut self, response: Self::Response) -> (Vec<Self::Item>, Option<Self>) {
        self.query.next_page_token = response.next_page_token();
        (response.items, self.query.next_page_token.is_some().then_some(self))
    }
}

endpoint! {
    /// Shows details for a dispute, by ID.
    GET "/v1/customer/disputes/{}" => Dispute,
    GetDispute {
        path dispute_id: "The id of the dispute.",
    }
}

endpoint! {
    /// Provides evidence. Only while the dispute waits for your response.
    POST "/v1/customer/disputes/{}/provide-evidence" => DisputeAction,
    ProvideEvidence {
        path dispute_id: "The id of the dispute.",
        body payload: EvidencePayload,
    }
}

endpoint! {
    /// Appeals the decision of a dispute with new evidence.
    POST "/v1/customer/disputes/{}/appeal" => DisputeAction,
    AppealDispute {
        path dispute_id: "The id of the dispute.",
        body payload: EvidencePayload,
    }
}

endpoint! {
    /// Accepts the claim of the buyer, which closes the dispute and refunds the buyer from your account.
    POST "/v1/customer/disputes/{}/accept-claim" => DisputeAction,
    AcceptClaim {
        path dispute_id: "The id of the dispute.",
        body payload: ClaimPayload,
    }
}

endpoint! {
    /// Sends a message to the buyer. Only in the stage [DisputeStage::Inquiry].
    POST "/v1/customer/disputes/{}/send-message" => DisputeAction,
    SendDisputeMessage {
        path dispute_id: "The id of the dispute.",
        body message: MessagePayload,
    }
}

endpoint! {
    /// Makes the buyer an offer. Only in the stage [DisputeStage::Inquiry].
    ///
    /// PayPal makes the refund by itself when the buyer accepts.
    POST "/v1/customer/disputes/{}/make-offer" => DisputeAction,
    MakeOffer {
        path dispute_id: "The id of the dispute.",
        body payload: OfferPayload,
    }
}

endpoint! {
    /// Accepts an offer, as the buyer.
    POST "/v1/customer/disputes/{}/accept-offer" => DisputeAction,
    AcceptOffer {
        path dispute_id: "The id of the dispute.",
        default_body payload: NotePayload,
    }
}

endpoint! {
    /// Denies an offer, as the buyer.
    POST "/v1/customer/disputes/{}/deny-offer" => DisputeAction,
    DenyOffer {
        path dispute_id: "The id of the dispute.",
        body reason: DenialPayload,
    }
}

endpoint! {
    /// Acknowledges that the buyer returned the items.
    POST "/v1/customer/disputes/{}/acknowledge-return-item" => DisputeAction,
    AcknowledgeReturn {
        path dispute_id: "The id of the dispute.",
        default_body payload: ReturnPayload,
    }
}

endpoint! {
    /// Provides information that supports your side, after the inquiry stage.
    POST "/v1/customer/disputes/{}/provide-supporting-info" => DisputeAction,
    ProvideSupportingInfo {
        path dispute_id: "The id of the dispute.",
        body info: SupportingInfoPayload,
    }
}

endpoint! {
    /// Escalates a dispute to PayPal for a decision.
    POST "/v1/customer/disputes/{}/escalate" => DisputeAction,
    EscalateDispute {
        path dispute_id: "The id of the dispute.",
        default_body payload: NotePayload,
    }
}

endpoint! {
    /// Decides a dispute. Works in the sandbox only.
    POST "/v1/customer/disputes/{}/adjudicate" => DisputeAction,
    AdjudicateDispute {
        path dispute_id: "The id of the dispute.",
        body payload: AdjudicationPayload,
    }
}

endpoint! {
    /// Asks for evidence. Works in the sandbox only.
    POST "/v1/customer/disputes/{}/require-evidence" => DisputeAction,
    RequireEvidence {
        path dispute_id: "The id of the dispute.",
        body payload: EvidenceRequest,
    }
}
