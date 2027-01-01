//! Calls the real sandbox of PayPal with the PAYPAL_CLIENTID and PAYPAL_SECRET of the environment or a `.env` file.
//!
//! Run it with `cargo test --test sandbox -- --ignored`. It deletes or cancels what it creates where PayPal allows that.

use color_eyre::Result;
use paypal_rs::{Client, PaypalEnv, orders::*, subscriptions::*, vault::*, webhooks::*};
use serde_json::json;

const RETURN_URL: &str = "https://example.com/return";
const CANCEL_URL: &str = "https://example.com/cancel";

fn client() -> Client {
    dotenvy::dotenv().ok();
    let variable = |name| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    Client::new(
        variable("PAYPAL_CLIENTID"),
        variable("PAYPAL_SECRET"),
        PaypalEnv::Sandbox,
    )
}

/// Returns the current time, with its nanoseconds.
fn now() -> chrono::DateTime<chrono::Utc> {
    std::time::SystemTime::now().into()
}

/// Returns an id that no earlier run has used.
fn unique(name: &str) -> String {
    let now = std::time::UNIX_EPOCH.elapsed().unwrap().as_millis();
    format!("paypal-rs-{name}-{now}")
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn order() -> Result<()> {
    let client = client();
    let payload = OrderPayload::capture(Money::eur("10.00")).paypal(RETURN_URL, CANCEL_URL);
    let create = CreateOrder::new(payload).request_id(unique("order"));
    let order = client.execute(&create).await?;
    let repeated = client.execute(&create).await?;
    assert_eq!(order.id, repeated.id);
    assert_eq!(order.status, OrderStatus::PayerActionRequired);
    assert!(order.approval_url().is_some());

    let change = PatchOperation::replace(
        "/purchase_units/@reference_id=='default'/amount",
        json!({ "currency_code": "EUR", "value": "12.00" }),
    );
    client.execute(&UpdateOrder::new(&order.id, vec![change])).await?;
    let order = client.execute(&ShowOrderDetails::new(&order.id)).await?;
    let amount = order.purchase_units.unwrap()[0].amount.clone().unwrap();
    assert_eq!(amount.value, "12.00");

    let error = client.execute(&CaptureOrder::new(&order.id)).await.unwrap_err();
    assert_eq!(error.issue(), Some("ORDER_NOT_APPROVED"), "{error}");
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn subscription() -> Result<()> {
    let client = client();
    let product = ProductPayload::new("paypal-rs test", ProductType::Digital);
    let product = client.execute(&CreateProduct::new(product)).await?;
    client.execute(&GetProduct::new(&product.id)).await?;
    let products = client.fetch_all(&ListProducts::new()).await?;
    assert!(products.iter().any(|other| other.id == product.id));

    let cycles = [
        BillingCycle::free_trial(IntervalUnit::Week, 2),
        BillingCycle::monthly(Money::eur("5.00")).sequence(2),
    ];
    let plan = PlanPayload::new(&product.id, "Monthly", cycles);
    let plan = client.execute(&CreatePlan::new(plan)).await?;

    let context = SubscriptionContext::new(RETURN_URL, CANCEL_URL);
    let payload = SubscriptionPayload::new(&plan.id)
        .application_context(context)
        .start_time(now() + chrono::TimeDelta::days(1));
    let subscription = client.execute(&CreateSubscription::new(payload)).await?;
    assert_eq!(subscription.status, SubscriptionStatus::ApprovalPending);
    assert!(subscription.approval_url().is_some());
    client.execute(&GetSubscription::new(&subscription.id)).await?;

    client.execute(&DeactivatePlan::new(&plan.id)).await?;
    let plan = client.execute(&GetPlan::new(&plan.id)).await?;
    assert_eq!(plan.status, Some(PlanStatus::Inactive));
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn webhook() -> Result<()> {
    let client = client();
    let url = format!("https://example.com/{}", unique("webhook"));
    let payload = WebhookPayload::new(url, ["PAYMENT.CAPTURE.COMPLETED"]);
    let webhook = client.execute(&CreateWebhook::new(payload)).await?;
    let listed = client.execute(&ListWebhooks::new()).await?;
    let forged = forged_event(&client, &webhook.id).await;
    client.execute(&DeleteWebhook::new(&webhook.id)).await?;
    assert!(matches!(forged, Err(WebhookError::InvalidSignature)), "{forged:?}");
    assert!(listed.webhooks.iter().any(|other| other.id == webhook.id));

    assert!(!client.execute(&ListEventTypes::new()).await?.event_types.is_empty());
    for event in client
        .execute(&ListWebhookEvents::new().query(EventQuery::new().start_time(now() - chrono::TimeDelta::days(2))))
        .await?
        .events
    {
        event.typed_resource()?;
    }
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn setup_token() -> Result<()> {
    let client = client();
    let payload = SetupTokenPayload::paypal(RETURN_URL, CANCEL_URL);
    let token = client.execute(&CreateSetupToken::new(payload)).await?;
    assert_eq!(token.status, Some(SetupTokenStatus::PayerActionRequired));
    assert!(token.approval_url().is_some());
    client.execute(&GetSetupToken::new(&token.id)).await?;
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn invoice() -> Result<()> {
    use paypal_rs::invoices::*;

    let client = client();
    let payload = InvoicePayload::new(
        InvoiceDetail::new(Currency::EUR),
        [Item::new("Mug", "1", Money::eur("10.00"))],
    )
    .primary_recipients([RecipientInfo::from_email("nobody@example.com")]);
    let draft = client.execute(&CreateDraftInvoice::new(payload.clone())).await?;
    client.execute(&DeleteInvoice::new(&draft.id)).await?;

    let mut invoice = client.execute(&CreateDraftInvoice::new(payload)).await?;
    let recipient = invoice.primary_recipients.clone().unwrap()[0]
        .billing_info
        .clone()
        .unwrap();
    assert_eq!(recipient.email_address.as_deref(), Some("nobody@example.com"));
    invoice.detail.note = Some("Thanks".to_string());
    let quiet = UpdateInvoiceQuery::new(false, false);
    let invoice = client.execute(&UpdateInvoice::new(invoice, quiet)).await?;
    assert_eq!(invoice.detail.note.as_deref(), Some("Thanks"));

    let send = SendInvoice::new(&invoice.id).payload(SendInvoicePayload::new().send_to_recipient(false));
    client.execute(&send).await?;
    let code = GenerateInvoiceQrCode::new(&invoice.id).params(QrCodeParams::new().width(200).height(200));
    assert!(client.execute(&code).await?.png.starts_with(b"\x89PNG\r\n"));
    client.execute(&RemindInvoice::new(&invoice.id)).await?;
    let payment = PaymentDetail::new(PaymentMethod::Cash)
        .payment_date(chrono::NaiveDate::from_ymd_opt(2024, 1, 2).unwrap())
        .amount(Money::eur("4.00"));
    let payment = client.execute(&RecordInvoicePayment::new(&invoice.id, payment)).await?;
    let paid = client.execute(&GetInvoice::new(&invoice.id)).await?;
    assert_eq!(paid.status, Status::PartiallyPaid);
    client
        .execute(&DeleteInvoicePayment::new(&invoice.id, &payment.payment_id))
        .await?;
    client.execute(&CancelInvoice::new(&invoice.id)).await?;

    let all = client.fetch_all(&ListInvoices::new()).await?;
    assert!(all.iter().any(|other| other.id == invoice.id));

    let search = InvoiceSearch::new()
        .recipient_email("nobody@example.com")
        .status([Status::Cancelled])
        .creation_date_range(TimeRange::new(now() - chrono::TimeDelta::days(2), now()))
        .total_amount_range(AmountRange::new(Money::eur("9.00"), Money::eur("11.00")));
    let found = client.fetch_all(&SearchInvoices::new().search(search)).await?;
    assert!(found.iter().all(|other| other.status == Status::Cancelled));
    Ok(())
}

async fn forged_event(client: &Client, webhook_id: &str) -> std::result::Result<WebhookEvent, WebhookError> {
    let mut headers = reqwest::header::HeaderMap::new();
    for (name, value) in [
        ("paypal-auth-algo", "SHA256withRSA"),
        (
            "paypal-cert-url",
            "https://api.sandbox.paypal.com/v1/notifications/certs/CERT-360caa42-fca2a594-5a29e601",
        ),
        ("paypal-transmission-id", "69cd13f0-d67a-11e5-baa3-778b53f4ae55"),
        ("paypal-transmission-sig", "Zm9yZ2Vk"),
        ("paypal-transmission-time", "2024-01-02T03:04:05Z"),
    ] {
        headers.insert(name, value.parse().unwrap());
    }
    let body = br#"{"id":"WH-1","event_type":"PAYMENT.CAPTURE.COMPLETED","resource_type":"capture","resource":{}}"#;
    client.verify_webhook(webhook_id, &headers, body).await
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn payout() -> Result<()> {
    use paypal_rs::payouts::*;

    let client = client();
    let item = PayoutItemPayload::to_email("nobody@example.com", Money::usd("1.00"));
    let header = SenderBatchHeader::new().sender_batch_id(unique("payout"));
    let payout = client
        .execute(&CreatePayout::new(PayoutPayload::new(header, [item])))
        .await?;
    let items = client
        .fetch_all(&GetPayout::new(&payout.batch_header.payout_batch_id))
        .await?;
    for item in items {
        client.execute(&GetPayoutItem::new(&item.payout_item_id)).await?;
    }
    Ok(())
}

fn test_card() -> PaymentCard {
    PaymentCard::new()
        .number("4111111111111111")
        .expiry("2030-01")
        .security_code("123")
        .name("Test Buyer")
}

/// Pays with a test card, which needs no buyer to approve it. <https://developer.paypal.com/api/rest/sandbox/card-testing/>
#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn card_payment_and_refund() -> Result<()> {
    use paypal_rs::payments::*;

    let client = client();
    let payload = OrderPayload::capture(Money::eur("10.00")).payment_source(PaymentSource::new().card(test_card()));
    let order = client
        .execute(&CreateOrder::new(payload).request_id(unique("card")))
        .await?;
    assert_eq!(order.status, OrderStatus::Completed, "{order:#?}");
    let capture = order.captures().next().unwrap();
    assert_eq!(capture.status, CaptureStatus::Completed, "{capture:#?}");

    let partial = RefundCapturedPayment::new(&capture.id)
        .payload(RefundPayload::partial(Money::eur("4.00")))
        .request_id(unique("partial"));
    let refund = client.execute(&partial).await?;
    assert_eq!(client.execute(&partial).await?.id, refund.id);
    assert_eq!(refund.amount, Some(Money::eur("4.00")));
    client.execute(&GetRefund::new(&refund.id)).await?;

    let rest = RefundCapturedPayment::new(&capture.id).request_id(unique("rest"));
    assert_eq!(client.execute(&rest).await?.amount, Some(Money::eur("6.00")));
    let capture = client.execute(&GetCapturedPayment::new(&capture.id)).await?;
    assert_eq!(capture.status, CaptureStatus::Refunded);
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn authorize_capture_and_void() -> Result<()> {
    use paypal_rs::payments::*;

    let client = client();
    let payload = OrderPayload::authorize(Money::eur("10.00")).payment_source(PaymentSource::new().card(test_card()));
    let order = client
        .execute(&CreateOrder::new(payload).request_id(unique("authorize")))
        .await?;
    let authorization = order.authorizations().next().unwrap();
    assert_eq!(authorization.status, AuthorizationStatus::Created);

    let part = CaptureAuthorizedPayment::new(&authorization.id)
        .payload(CapturePayload::partial(Money::eur("3.00")))
        .request_id(unique("part"));
    assert_eq!(client.execute(&part).await?.amount, Some(Money::eur("3.00")));
    client.execute(&VoidAuthorizedPayment::new(&authorization.id)).await?;
    client.execute(&GetAuthorizedPayment::new(&authorization.id)).await?;
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn save_a_card_and_pay_with_it() -> Result<()> {
    let client = client();
    let setup = SetupCard::new()
        .number("4111111111111111")
        .expiry("2030-01")
        .security_code("123")
        .name("Test Buyer");
    let setup = SetupTokenPayload::new(SetupPaymentSource::new().card(setup));
    let setup = client.execute(&CreateSetupToken::new(setup)).await?;
    assert_eq!(setup.status, Some(SetupTokenStatus::Approved));
    let token = client
        .execute(&CreatePaymentToken::new(PaymentTokenPayload::from_setup_token(
            &setup.id,
        )))
        .await?;

    client.execute(&GetPaymentToken::new(&token.id)).await?;

    // The sandbox answers with an empty list even for a customer that has a token.
    let customer = token.customer.clone().unwrap().id.unwrap();
    client
        .fetch_all(&ListPaymentTokens::new(PaymentTokenQuery::new(customer)))
        .await?;

    let payload = OrderPayload::capture(Money::eur("5.00")).payment_source(PaymentSource::from_saved_card(&token.id));
    let order = client
        .execute(&CreateOrder::new(payload).request_id(unique("saved-card")))
        .await?;
    client.execute(&DeletePaymentToken::new(&token.id)).await?;
    assert_eq!(order.status, OrderStatus::Completed, "{order:#?}");
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn invoice_template() -> Result<()> {
    use paypal_rs::invoices::*;

    let client = client();
    let info = TemplateInfo::new(InvoiceDetail::new(Currency::EUR)).items([Item::new("Mug", "1", Money::eur("10.00"))]);
    let name = unique("template");
    let payload = TemplatePayload::new(&name, info).unit_of_measure(UnitOfMeasure::Quantity);
    let template = client.execute(&CreateInvoiceTemplate::new(payload.clone())).await?;
    let listed = client.fetch_all(&ListInvoiceTemplates::new()).await?;

    let hidden = TemplateSetting::new("items.tax", DisplayPreference::new(true));
    let changed = payload.settings(TemplateSettings::new().template_item_settings([hidden]));
    client
        .execute(&UpdateInvoiceTemplate::new(&template.id, changed))
        .await?;
    client.execute(&GetInvoiceTemplate::new(&template.id)).await?;
    client.execute(&DeleteInvoiceTemplate::new(&template.id)).await?;
    assert!(listed.iter().any(|other| other.id == template.id), "{listed:#?}");
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn tracking() -> Result<()> {
    use paypal_rs::tracking::*;

    let client = client();
    let payload = OrderPayload::capture(Money::eur("3.00")).payment_source(PaymentSource::new().card(test_card()));
    let order = client
        .execute(&CreateOrder::new(payload).request_id(unique("tracking")))
        .await?;
    let capture = order.captures().next().unwrap().id.clone();

    let tracker = OrderTrackerPayload::new(&capture, "443844607820", "FEDEX");
    let order = client.execute(&AddOrderTracker::new(&order.id, tracker)).await?;
    let units = order.purchase_units.unwrap();
    let trackers = units[0].shipping.as_ref().unwrap().trackers.as_ref().unwrap();
    let cancel = PatchOperation::replace("/status", "CANCELLED");
    client
        .execute(&UpdateOrderTracker::new(&order.id, &trackers[0].id, [cancel]))
        .await?;

    let payload = TrackerPayload::new(&capture, TrackingStatus::Shipped)
        .tracking_number("443844607821")
        .carrier("FEDEX");
    let added = client
        .execute(&AddTrackers::new(TrackersPayload::new([payload.clone()])))
        .await?;
    assert!(added.errors.is_empty(), "{:?}", added.errors);
    let id = added.tracker_identifiers[0].id();
    let found = client.execute(&GetTracker::new(&id)).await?;
    assert_eq!(found.id(), id);
    let listed = client.execute(&ListTrackers::new(TrackerQuery::new(&capture))).await?;
    assert!(!listed.trackers.is_empty());

    let delivered = payload.status(TrackingStatus::Delivered);
    client.execute(&UpdateTracker::new(&id, delivered)).await?;
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn reports() -> Result<()> {
    use paypal_rs::reports::*;

    let client = client();
    let balances = client.execute(&ListBalances::new()).await?;
    assert!(!balances.balances.is_empty());

    client
        .execute(&ListBalances::new().query(BalanceQuery::new().as_of_time(now())))
        .await?;
    let search = TransactionSearch::new(now() - chrono::TimeDelta::days(30), now()).fields("all");
    let transactions = client.fetch_all(&SearchTransactions::new(search)).await?;
    println!("{} transactions: {transactions:#?}", transactions.len());
    Ok(())
}

#[tokio::test]
#[ignore = "needs sandbox credentials"]
async fn disputes() -> Result<()> {
    use paypal_rs::disputes::*;

    let client = client();
    let query = DisputeQuery::new()
        .page_size(2)
        .start_time(now() - chrono::TimeDelta::days(30));
    client.fetch_all(&ListDisputes::new().query(query)).await?;
    for dispute in client.fetch_all(&ListDisputes::new()).await? {
        client.execute(&GetDispute::new(&dispute.dispute_id)).await?;
    }
    let error = client
        .execute(&ProvideEvidence::new("PP-D-1", [Evidence::shipped("DHL", "1")]))
        .await
        .unwrap_err();
    assert!(matches!(error, paypal_rs::ResponseError::ApiError(_)), "{error}");
    println!("{error}");
    Ok(())
}
