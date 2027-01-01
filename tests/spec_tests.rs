//! Compares the types of the crate with PayPal's OpenAPI specs.
//!
//! `scripts/spec_samples.py` makes the samples from <https://github.com/paypal/paypal-rest-api-specifications>.

use paypal_rs::{
    disputes, invoices, orders::*, payments::*, payouts::*, reports, subscriptions::*, tracking, vault::*, webhooks::*,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

#[derive(serde::Deserialize)]
struct Samples {
    #[serde(rename = "type")]
    rust_type: String,
    samples: Vec<Box<serde_json::value::RawValue>>,
}

fn round_trip<T: DeserializeOwned + Serialize>(json: &str) -> Result<Value, serde_json::Error> {
    serde_json::to_value(serde_json::from_str::<T>(json)?)
}

/// Collects where the written value differs from the sample, and which fields it lacks.
fn compare(path: &str, sample: &Value, written: &Value, wrong: &mut Vec<String>, missing: &mut Vec<String>) {
    match (sample, written) {
        (Value::Object(sample), Value::Object(written)) => {
            for (key, value) in sample {
                let path = format!("{path}.{key}");
                match written.get(key) {
                    Some(written) => compare(&path, value, written, wrong, missing),
                    None => missing.push(path),
                }
            }
            // A list that the sample leaves out is read as an empty one.
            let extra = written.iter().filter(|(key, value)| {
                !sample.contains_key(*key) && value.as_array().is_none_or(|list| !list.is_empty())
            });
            wrong.extend(extra.map(|(key, _)| format!("{path}.{key} is not in the spec")));
        }
        (Value::Array(sample), Value::Array(written)) if sample.len() == written.len() => {
            for (sample, written) in sample.iter().zip(written) {
                compare(path, sample, written, wrong, missing);
            }
        }
        _ if sample == written => {}
        _ => wrong.push(format!("{path}: {sample} became {written}")),
    }
}

#[test]
fn types_match_the_spec() {
    let all: Vec<Samples> = serde_json::from_str(include_str!("resources/paypal_spec_samples.json")).unwrap();
    let mut wrong = Vec::new();
    let mut missing = Vec::new();
    for Samples { rust_type, samples } in &all {
        let round_trip = match rust_type.as_str() {
            "OrderPayload" => round_trip::<OrderPayload>,
            "PaymentSource" => round_trip::<PaymentSource>,
            "PaymentSourceResponse" => round_trip::<PaymentSourceResponse>,
            "Order" => round_trip::<Order>,
            "invoices::InvoicePayload" => round_trip::<invoices::InvoicePayload>,
            "invoices::Invoice" => round_trip::<invoices::Invoice>,
            "invoices::InvoiceList" => round_trip::<invoices::InvoiceList>,
            "invoices::PaymentDetail" => round_trip::<invoices::PaymentDetail>,
            "invoices::RefundDetail" => round_trip::<invoices::RefundDetail>,
            "invoices::CancelReason" => round_trip::<invoices::CancelReason>,
            "invoices::SendInvoicePayload" => round_trip::<invoices::SendInvoicePayload>,
            "OrderTrackerPayload" => round_trip::<OrderTrackerPayload>,
            "invoices::InvoiceSearch" => round_trip::<invoices::InvoiceSearch>,
            "invoices::QrCodeParams" => round_trip::<invoices::QrCodeParams>,
            "invoices::TemplatePayload" => round_trip::<invoices::TemplatePayload>,
            "invoices::InvoiceTemplate" => round_trip::<invoices::InvoiceTemplate>,
            "invoices::TemplateList" => round_trip::<invoices::TemplateList>,
            "disputes::DisputeList" => round_trip::<disputes::DisputeList>,
            "disputes::Dispute" => round_trip::<disputes::Dispute>,
            "disputes::DisputeAction" => round_trip::<disputes::DisputeAction>,
            "disputes::Evidence" => round_trip::<disputes::Evidence>,
            "disputes::OfferPayload" => round_trip::<disputes::OfferPayload>,
            "disputes::DenialPayload" => round_trip::<disputes::DenialPayload>,
            "disputes::NotePayload" => round_trip::<disputes::NotePayload>,
            "disputes::AdjudicationPayload" => round_trip::<disputes::AdjudicationPayload>,
            "disputes::EvidenceRequest" => round_trip::<disputes::EvidenceRequest>,
            "reports::TransactionReport" => round_trip::<reports::TransactionReport>,
            "reports::BalanceReport" => round_trip::<reports::BalanceReport>,
            "tracking::AddedTrackers" => round_trip::<tracking::AddedTrackers>,
            "tracking::Tracker" => round_trip::<tracking::Tracker>,
            "tracking::TrackerPayload" => round_trip::<tracking::TrackerPayload>,
            "CapturePayload" => round_trip::<CapturePayload>,
            "RefundPayload" => round_trip::<RefundPayload>,
            "Authorization" => round_trip::<Authorization>,
            "Capture" => round_trip::<Capture>,
            "Refund" => round_trip::<Refund>,
            "ProductPayload" => round_trip::<ProductPayload>,
            "Product" => round_trip::<Product>,
            "ProductList" => round_trip::<ProductList>,
            "PlanPayload" => round_trip::<PlanPayload>,
            "Plan" => round_trip::<Plan>,
            "PlanList" => round_trip::<PlanList>,
            "PricingUpdate" => round_trip::<PricingUpdate>,
            "SubscriptionPayload" => round_trip::<SubscriptionPayload>,
            "Subscription" => round_trip::<Subscription>,
            "SubscriptionRevision" => round_trip::<SubscriptionRevision>,
            "RevisedSubscription" => round_trip::<RevisedSubscription>,
            "SubscriptionReason" => round_trip::<SubscriptionReason>,
            "SubscriptionCapture" => round_trip::<SubscriptionCapture>,
            "SubscriptionTransaction" => round_trip::<SubscriptionTransaction>,
            "TransactionList" => round_trip::<TransactionList>,
            "SetupTokenPayload" => round_trip::<SetupTokenPayload>,
            "SetupToken" => round_trip::<SetupToken>,
            "PaymentTokenPayload" => round_trip::<PaymentTokenPayload>,
            "PaymentToken" => round_trip::<PaymentToken>,
            "PaymentTokenList" => round_trip::<PaymentTokenList>,
            "PayoutPayload" => round_trip::<PayoutPayload>,
            "Payout" => round_trip::<Payout>,
            "PayoutBatch" => round_trip::<PayoutBatch>,
            "PayoutItem" => round_trip::<PayoutItem>,
            "WebhookPayload" => round_trip::<WebhookPayload>,
            "WebhookList" => round_trip::<WebhookList>,
            "EventTypeList" => round_trip::<EventTypeList>,
            "WebhookEvent" => round_trip::<WebhookEvent>,
            "WebhookEventList" => round_trip::<WebhookEventList>,
            "ResendPayload" => round_trip::<ResendPayload>,
            "SimulatePayload" => round_trip::<SimulatePayload>,
            "WebhookSignature" => round_trip::<WebhookSignature>,
            "WebhookVerification" => round_trip::<WebhookVerification>,
            _ => panic!("add {rust_type} to this test"),
        };
        for sample in samples {
            match round_trip(sample.get()) {
                Ok(written) => {
                    let sample = serde_json::from_str(sample.get()).unwrap();
                    compare(rust_type, &sample, &written, &mut wrong, &mut missing);
                }
                Err(error) => wrong.push(format!("{rust_type}: {error} in {:.300}", sample.get())),
            }
        }
    }
    wrong.sort();
    wrong.dedup();
    missing.sort();
    missing.dedup();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    // A misspelled optional field shows up here only, because reading ignores what it does not know.
    let missing = missing.join("\n") + "\n";
    if std::env::var_os("UPDATE_UNCOVERED").is_some() {
        std::fs::write("tests/resources/uncovered_fields.txt", &missing).unwrap();
    }
    let known = std::fs::read_to_string("tests/resources/uncovered_fields.txt").unwrap();
    let new: Vec<_> = missing
        .lines()
        .filter(|field| !known.lines().any(|known| known == *field))
        .collect();
    assert!(
        new.is_empty(),
        "the crate lacks these fields of the specs. Add them, or accept them with UPDATE_UNCOVERED=1:\n{}",
        new.join("\n")
    );
}
