use paypal_rs::{Client, PaypalEnv, orders::*};
use wiremock::matchers::{basic_auth, bearer_token, body_string, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn create_client(url: &str) -> Client {
    Client::new(
        "clientid".to_string(),
        "secret".to_string(),
        PaypalEnv::Mock(url.to_string()),
    )
}

#[tokio::test]
async fn test_create_order() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let mock_server = MockServer::start().await;

    let access_token: serde_json::Value = serde_json::from_str(include_str!("resources/oauth_token.json")).unwrap();

    Mock::given(method("POST"))
        .and(path("/v1/oauth2/token"))
        .and(basic_auth("clientid", "secret"))
        .and(header("Content-Type", "application/x-www-form-urlencoded"))
        .and(body_string("grant_type=client_credentials"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&access_token))
        .mount(&mock_server)
        .await;

    let response_body: serde_json::Value =
        serde_json::from_str(include_str!("resources/create_order_response.json")).unwrap();

    Mock::given(method("POST"))
        .and(path("/v2/checkout/orders"))
        .and(bearer_token("TESTBEARERTOKEN"))
        .and(header("Content-Type", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&response_body))
        .mount(&mock_server)
        .await;

    let client = create_client(&mock_server.uri());

    let address = Address::new()
        .address_line_1("2211 N First Street")
        .address_line_2("17.3.160")
        .admin_area_1("CA")
        .admin_area_2("San Jose")
        .postal_code("95131")
        .country_code("US");
    let credential = StoredCredential::new("MERCHANT", "RECURRING")
        .usage("SUBSEQUENT")
        .previous_network_transaction_reference(TransactionReference::new("156GHJ654SFH543").network("VISA"));
    let card = PaymentCard::new()
        .number("4111111111111111")
        .expiry("2020-02")
        .name("John Doe")
        .billing_address(address)
        .stored_credential(credential);
    let order = OrderPayload::authorize(Money::usd("100.00")).payment_source(PaymentSource::new().card(card));

    let order = client.execute(&CreateOrder::new(order)).await?;
    assert_eq!(order.status, OrderStatus::Completed);
    let authorization = order.authorizations().next().unwrap();
    assert_eq!(authorization.id, "0AW2184448108334S");

    Ok(())
}

#[test]
fn paypal_checkout_json() {
    let payload = OrderPayload::capture(Money::eur("10.00")).paypal("https://a.example", "https://b.example");
    assert_eq!(
        serde_json::to_value(payload).unwrap(),
        serde_json::json!({
            "intent": "CAPTURE",
            "purchase_units": [{ "amount": { "currency_code": "EUR", "value": "10.00" } }],
            "payment_source": { "paypal": { "experience_context": {
                "return_url": "https://a.example",
                "cancel_url": "https://b.example",
                "user_action": "PAY_NOW"
            } } }
        })
    );
}

/// The id of an order reaches the server through the browser of the buyer, who can change it.
#[test]
fn an_id_cannot_change_the_endpoint() {
    for id in [
        "../../../v1/payments/payouts",
        "..",
        ".",
        "%2e%2e",
        "..\\..",
        "x/../../y",
        "x?a=b",
        "x#y",
        "a b\n\u{e9}",
    ] {
        let url = PaypalEnv::Sandbox.make_url(&CaptureOrder::new(id).relative_path());
        let url = reqwest::Url::parse(&url).unwrap();
        let segments: Vec<_> = url.path_segments().unwrap().collect();
        assert_eq!(segments.len(), 5, "{id:?} became {url}");
        assert_eq!(segments[..3], ["v2", "checkout", "orders"], "{id:?} became {url}");
        assert_eq!(segments[4], "capture", "{id:?} became {url}");
        assert_eq!((url.query(), url.fragment()), (None, None), "{id:?} became {url}");
    }
}
