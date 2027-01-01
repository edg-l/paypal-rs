#!/usr/bin/env python3
"""Writes tests/resources/paypal_spec_samples.json from PayPal's OpenAPI specs.

For each schema in TYPES it writes one object with only the required fields, and a full one, and partial ones until every
enum value was used once. tests/spec_tests.rs reads them into the types of the crate. Needs the `gh` command, logged in.

Usage: scripts/spec_samples.py [FOLDER WITH THE SPECS]
"""
import json
import pathlib
import re
import subprocess
import sys

REPO = "repos/paypal/paypal-rest-api-specifications/contents/openapi"
# The Rust type, and the schema it stands for.
TYPES = {
    "checkout_orders_v2": {
        "OrderPayload": "order_request",
        "PaymentSource": "payment_source",
        "PaymentSourceResponse": "payment_source_response",
        "Order": "order",
        "OrderTrackerPayload": "order_tracker_request",
    },
    "invoicing_v2": {
        "invoices::InvoicePayload": "invoice",
        "invoices::Invoice": "invoice",
        "invoices::InvoiceList": "invoices",
        "invoices::PaymentDetail": "payment_detail",
        "invoices::RefundDetail": "refund_detail",
        "invoices::CancelReason": "notification",
        "invoices::SendInvoicePayload": "notification",
        "invoices::InvoiceSearch": "search_data",
        "invoices::QrCodeParams": "qr_config",
        "invoices::TemplatePayload": "template",
        "invoices::InvoiceTemplate": "template",
        "invoices::TemplateList": "templates",
    },
    "customer_disputes_v1": {
        "disputes::DisputeList": "dispute_search",
        "disputes::Dispute": "dispute",
        "disputes::DisputeAction": "subsequent_action",
        "disputes::Evidence": "evidence",
        "disputes::OfferPayload": "make_offer",
        "disputes::DenialPayload": "deny_offer",
        "disputes::NotePayload": "accept_offer",
        "disputes::AdjudicationPayload": "adjudicate",
        "disputes::EvidenceRequest": "require_evidence",
    },
    "reporting_transactions_v1": {
        "reports::TransactionReport": "search_response",
        "reports::BalanceReport": "balances_response",
    },
    "shipping_shipment_tracking_v1": {
        "tracking::AddedTrackers": "batch_tracker_collection",
        "tracking::Tracker": "tracker",
        "tracking::TrackerPayload": "tracker",
    },
    "payments_payment_v2": {
        "CapturePayload": "capture_request",
        "RefundPayload": "refund_request",
        "Authorization": "authorization-2",
        "Capture": "capture-2",
        "Refund": "refund",
    },
    "catalogs_products_v1": {
        "ProductPayload": "product_request_POST",
        "Product": "product",
        "ProductList": "product_collection",
    },
    "billing_subscriptions_v1": {
        "PlanPayload": "plan_request_POST",
        "Plan": "plan",
        "PlanList": "plan_collection",
        "PricingUpdate": "update_pricing_schemes_list_request",
        "SubscriptionPayload": "subscription_request_post",
        "Subscription": "subscription",
        "SubscriptionRevision": "subscription_revise_request",
        "RevisedSubscription": "subscription_revise_response",
        "SubscriptionReason": "subscription_suspend_request",
        "SubscriptionCapture": "subscription_capture_request",
        "SubscriptionTransaction": "transaction",
        "TransactionList": "transactions_list",
    },
    "vault_payment_tokens_v3": {
        "SetupTokenPayload": "setup_token_request",
        "SetupToken": "setup_token_response",
        "PaymentTokenPayload": "payment_token_request",
        "PaymentToken": "payment_token_response",
        "PaymentTokenList": "customer_vault_payment_tokens_response",
    },
    "payments_payouts_batch_v1": {
        "PayoutPayload": "create_payout_request",
        "Payout": "payout",
        "PayoutBatch": "payout_batch",
        "PayoutItem": "payout_item",
    },
    "notifications_webhooks_v1": {
        "WebhookPayload": "webhook",
        "WebhookList": "WebhookList",
        "EventTypeList": "EventTypeList",
        "WebhookEvent": "event",
        "WebhookEventList": "EventList",
        "ResendPayload": "event_resend",
        "SimulatePayload": "simulate_event",
        "WebhookSignature": "verify_webhook_signature",
        "WebhookVerification": "verify_webhook_signature_response",
    },
}
# The product categories are the one longer enum. The crate has them as a string.
LONGEST_ENUM = 40
# Plain strings in the specs, which list their values in the description only.
BY_KEY = {"currency": "EUR", "recipient_type": "EMAIL", "recipient_wallet": "PAYPAL"}
BY_NAME = {"currency_code": "EUR", "country_code": "ES", "percentage": "10.5"}


# Optional in the specs, which mark hardly any field of a response as required, but part of every real response.
ALWAYS = {"id", "status", "batch_header", "plan_id", "name", "event_type", "resource", "amount", "store_in_vault", "currency_code", "value", "items", "dispute_id", "display_preference", "template_info", "detail", "hidden"}


class Sampler:
    def __init__(self, schemas, full, turn):
        self.schemas, self.full, self.turn = schemas, full, turn
        self.longest_enum = 0
        self.new_values = 0

    def flatten(self, schema):
        """Merges a schema with the ones it extends."""
        merged = {k: v for k, v in schema.items() if k not in ("allOf", "properties", "required")}
        properties, required = {}, set()
        for parent in schema.get("allOf", []):
            parent = self.flatten(self.resolve(parent))
            properties.update(parent.pop("properties", {}))
            required |= parent.pop("required", set())
            merged = {**parent, **merged}
        properties.update(schema.get("properties", {}))
        own = schema.get("required", [])
        required |= set(own if isinstance(own, list) else [])
        return {**merged, "properties": properties, "required": required}

    def resolve(self, schema):
        while "$ref" in schema:
            schema = self.schemas[schema["$ref"].split("/")[-1]]
        return schema

    def names(self, schema):
        """Returns the names of a schema and of the ones it extends, without the numbers that tell copies apart."""
        found = []
        while "$ref" in schema:
            name = schema["$ref"].split("/")[-1]
            found.append(re.sub(r"-\d+$", "", name))
            schema = self.schemas[name]
        for parent in schema.get("allOf", []):
            found += self.names(parent)
        return found

    def sample(self, schema, depth=0):
        names = self.names(schema)
        schema = self.resolve(schema)
        for name in names:
            if name in BY_NAME:
                return BY_NAME[name]
        schema = self.flatten(schema)
        if "enum" in schema:
            if len(schema["enum"]) <= LONGEST_ENUM:
                self.longest_enum = max(self.longest_enum, len(schema["enum"]))
            self.new_values += self.turn < len(schema["enum"])
            return schema["enum"][self.turn % len(schema["enum"])]
        kind = schema.get("type")
        if schema["properties"] or kind == "object":
            result = {}
            for key, value in schema["properties"].items():
                required = key in schema["required"] or key in ALWAYS
                if not required and (not self.full or depth >= 12):
                    continue
                before = self.new_values
                sampled = BY_KEY.get(key) or self.sample(value, depth + 1)
                # After the first full sample, only what holds an enum value that was not used yet is of interest.
                if required or self.turn == 0 or self.new_values > before:
                    result[key] = sampled
            return result
        if kind == "array":
            return [self.sample(schema.get("items", {"type": "string"}), depth + 1)]
        if kind in ("integer", "number"):
            return 1
        if kind == "boolean":
            return True
        form = " ".join([str(schema.get("format", "")), *names])
        if "date_time" in form or "date-time" in form:
            return "2024-01-02T03:04:05Z"
        if "date_no" in form:
            return "2024-01-02"
        return "1"


def main():
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
    samples = []
    for spec, types in TYPES.items():
        if folder:
            text = (folder / f"{spec}.json").read_text()
        else:
            command = ["gh", "api", "-H", "Accept: application/vnd.github.raw", f"{REPO}/{spec}.json"]
            text = subprocess.run(command, check=True, capture_output=True, text=True).stdout
        schemas = json.loads(text)["components"]["schemas"]
        for rust_type, schema in types.items():
            reference = {"$ref": f"#/{schema}"}
            found = [Sampler(schemas, False, 0).sample(reference)]
            turn, turns = 0, 1
            while turn < turns:
                sampler = Sampler(schemas, True, turn)
                found.append(sampler.sample(reference))
                turns = max(turns, sampler.longest_enum)
                turn += 1
            samples.append({"type": rust_type, "samples": found})
    target = pathlib.Path(__file__).parent.parent / "tests/resources/paypal_spec_samples.json"
    target.write_text("[\n" + ",\n".join(json.dumps(s, separators=(",", ":")) for s in samples) + "\n]\n")


if __name__ == "__main__":
    main()
