use paypal_rs::{
    api::orders::*,
    data::{common::AddressBuilder, orders::*},
};
use paypal_rs::{Client, PaypalEnv};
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

    let order = OrderPayloadBuilder::default()
        .intent(Intent::Authorize)
        .purchase_units(vec![PurchaseUnitBuilder::default()
            .reference_id("d9f80740-38f0-11e8-b467-0ed5f89f718b")
            .amount(Amount::usd("100.00"))
            .build()?])
        .payment_source(
            OrderPaymentSourceBuilder::default()
                .card(
                    PaymentCardBuilder::default()
                        .number("4111111111111111")
                        .expiry("2020-02")
                        .name("John Doe")
                        .billing_address(
                            AddressBuilder::default()
                                .address_line_1("2211 N First Street")
                                .address_line_2("17.3.160")
                                .admin_area_1("CA")
                                .admin_area_2("San Jose")
                                .postal_code("95131")
                                .country_code("US")
                                .build()?,
                        )
                        .stored_credential(
                            StoredCredentialBuilder::default()
                                .payment_initiator("MERCHANT")
                                .payment_type("RECURRING")
                                .usage("SUBSEQUENT")
                                .previous_network_transaction_reference(
                                    TransactionReferenceBuilder::default()
                                        .id("156GHJ654SFH543")
                                        .network("VISA")
                                        .build()?,
                                )
                                .build()?,
                        )
                        .build()?,
                )
                .build()?,
        )
        .build()?;

    let order = client.execute(&CreateOrder::new(order)).await?;
    assert_eq!(order.status, OrderStatus::Completed);
    let authorization = order.authorizations().next().unwrap();
    assert_eq!(authorization.id, "0AW2184448108334S");

    Ok(())
}
