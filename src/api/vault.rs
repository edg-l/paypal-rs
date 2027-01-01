//! Save payment methods for later payments.
//!
//! To save one without a payment, create a setup token, have the buyer approve it, and create a payment token from it.
//! To save one during a payment, set the `attributes` of the payment source of an order.
//!
//! Reference: <https://developer.paypal.com/docs/api/payment-tokens/v3/>

use crate::{data::vault::*, endpoint::endpoint};

endpoint! {
    /// Creates a setup token, which holds a payment method until the buyer approves it.
    POST "/v3/vault/setup-tokens" => SetupToken,
    CreateSetupToken {
        body payload: SetupTokenPayload,
    }
}

endpoint! {
    /// Shows details for a setup token, by ID.
    GET "/v3/vault/setup-tokens/{}" => SetupToken,
    GetSetupToken {
        path token_id: "The id of the setup token.",
    }
}

endpoint! {
    /// Saves a payment method.
    POST "/v3/vault/payment-tokens" => PaymentToken,
    CreatePaymentToken {
        body payload: PaymentTokenPayload,
    }
}

endpoint! {
    /// Lists the saved payment methods of a customer.
    GET "/v3/vault/payment-tokens" => PaymentTokenList,
    ListPaymentTokens {
        query query: PaymentTokenQuery,
    }
}

endpoint! {
    /// Shows details for a saved payment method, by ID.
    GET "/v3/vault/payment-tokens/{}" => PaymentToken,
    GetPaymentToken {
        path token_id: "The id of the payment token.",
    }
}

endpoint! {
    /// Deletes a saved payment method, by ID.
    DELETE "/v3/vault/payment-tokens/{}" => (),
    DeletePaymentToken {
        path token_id: "The id of the payment token.",
    }
}
