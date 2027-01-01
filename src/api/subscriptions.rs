//! Create plans and the subscriptions to them.
//!
//! Reference: <https://developer.paypal.com/docs/api/subscriptions/v1/>

use crate::data::{common::*, subscriptions::*};
use crate::endpoint::{endpoint, paged};

endpoint! {
    /// Creates a plan for a product.
    POST "/v1/billing/plans" => Plan,
    CreatePlan {
        body payload: PlanPayload,
        idempotent request_id,
    }
}

endpoint! {
    /// Lists plans. The items lack some fields of a plan.
    GET "/v1/billing/plans" => PlanList,
    ListPlans {
        default_query query: PlanQuery,
    }
}

paged!(ListPlans, Plan, plans);

endpoint! {
    /// Shows details for a plan, by ID.
    GET "/v1/billing/plans/{}" => Plan,
    GetPlan {
        path plan_id: "The id of the plan.",
    }
}

endpoint! {
    /// Updates the description, name, payment preferences or tax percentage of a plan.
    PATCH "/v1/billing/plans/{}" => (),
    UpdatePlan {
        path plan_id: "The id of the plan.",
        body operations: Vec<PatchOperation>,
    }
}

endpoint! {
    /// Activates a plan, by ID.
    POST "/v1/billing/plans/{}/activate" => (),
    ActivatePlan {
        path plan_id: "The id of the plan.",
    }
}

endpoint! {
    /// Deactivates a plan, by ID. It can have no new subscriptions after that.
    POST "/v1/billing/plans/{}/deactivate" => (),
    DeactivatePlan {
        path plan_id: "The id of the plan.",
    }
}

endpoint! {
    /// Updates the prices of a plan.
    ///
    /// Existing subscriptions get the new price too, except for a payment that is due within 10 days.
    POST "/v1/billing/plans/{}/update-pricing-schemes" => (),
    UpdatePlanPricing {
        path plan_id: "The id of the plan.",
        body payload: PricingUpdate,
    }
}

endpoint! {
    /// Creates a subscription. Send the buyer to its [approval page](Subscription::approval_url) next.
    POST "/v1/billing/subscriptions" => Subscription,
    CreateSubscription {
        body payload: SubscriptionPayload,
        idempotent request_id,
    }
}

endpoint! {
    /// Shows details for a subscription, by ID.
    GET "/v1/billing/subscriptions/{}" => Subscription,
    GetSubscription {
        path subscription_id: "The id of the subscription.",
    }
}

endpoint! {
    /// Updates a subscription, such as its custom id or the outstanding balance.
    PATCH "/v1/billing/subscriptions/{}" => (),
    UpdateSubscription {
        path subscription_id: "The id of the subscription.",
        body operations: Vec<PatchOperation>,
    }
}

endpoint! {
    /// Changes the plan or the quantity of a subscription. The buyer has to [approve](RevisedSubscription::approval_url) it.
    POST "/v1/billing/subscriptions/{}/revise" => RevisedSubscription,
    ReviseSubscription {
        path subscription_id: "The id of the subscription.",
        body payload: SubscriptionRevision,
    }
}

endpoint! {
    /// Suspends a subscription, for a reason such as `"Requested by the customer"`.
    POST "/v1/billing/subscriptions/{}/suspend" => (),
    SuspendSubscription {
        path subscription_id: "The id of the subscription.",
        body reason: SubscriptionReason,
    }
}

endpoint! {
    /// Cancels a subscription, for a reason such as `"Requested by the customer"`. This cannot be undone.
    POST "/v1/billing/subscriptions/{}/cancel" => (),
    CancelSubscription {
        path subscription_id: "The id of the subscription.",
        body reason: SubscriptionReason,
    }
}

endpoint! {
    /// Activates a suspended subscription, for a reason such as `"Requested by the customer"`.
    POST "/v1/billing/subscriptions/{}/activate" => (),
    ActivateSubscription {
        path subscription_id: "The id of the subscription.",
        body reason: SubscriptionReason,
    }
}

endpoint! {
    /// Collects the unpaid amount of a subscription.
    ///
    /// The response is `None` while the payment is still being processed.
    POST "/v1/billing/subscriptions/{}/capture" => Option<SubscriptionTransaction>,
    CaptureSubscription {
        path subscription_id: "The id of the subscription.",
        body payload: SubscriptionCapture,
        idempotent request_id,
    }
}

endpoint! {
    /// Lists the payments of a subscription.
    GET "/v1/billing/subscriptions/{}/transactions" => TransactionList,
    ListSubscriptionTransactions {
        path subscription_id: "The id of the subscription.",
        query query: TransactionQuery,
    }
}
