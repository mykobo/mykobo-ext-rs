use httpmock::prelude::*;
use mykobo_ext_rs::monitoring::models::AddressScreeningResponse;
use mykobo_ext_rs::monitoring::{MerkelScienceMonitoring, MonitoringResult};
use reqwest::Client;
use serde_json::json;

fn create_mock_client(mock_server: &MockServer) -> MerkelScienceMonitoring {
    MerkelScienceMonitoring {
        host: format!("http://{}", mock_server.address()),
        api_key: "test-api-key".to_string(),
        client: Client::new(),
    }
}

#[tokio::test]
async fn test_screen_address_returns_monitoring_result() {
    let mock_server = MockServer::start();

    let response_payload = json!({
        "identifier": "GCGRZQ2OZWQVUWSRAFXSNL3N2KF4IVDOONNFBRP2G3622JJYCUYBCQE6",
        "blockchain": 13,
        "blockchain_verbose": "Stellar",
        "type": null,
        "type_verbose": null,
        "total_incoming_value": "100.0000",
        "total_incoming_value_usd": "10.00",
        "total_outgoing_value": "50.0000",
        "total_outgoing_value_usd": "5.00",
        "balance": 50.0,
        "earliest_transaction_time": "2023-01-01T00:00:00Z",
        "latest_transaction_time": "2025-01-01T00:00:00Z",
        "risk_level": 0,
        "risk_level_verbose": "No Risk Detected",
        "created_at": "2025-01-01T00:00:00Z",
        "updated_at": "2025-01-01T00:00:00Z",
        "workspace": {
            "name": "Mykobo",
            "slug": "mykobo"
        },
        "originator": [],
        "beneficiary": [],
        "tags": {
            "owner": {},
            "user": {}
        },
        "digital_assets": [],
        "custom_tags": [],
        "is_megahub": false,
        "customer_id": null
    });

    mock_server.mock(|when, then| {
        when.method(POST)
            .path("/api/v4.2/addresses/")
            .header("X-API-KEY", "test-api-key");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(response_payload);
    });

    let client = create_mock_client(&mock_server);
    let result = client
        .screen_address(
            "GCGRZQ2OZWQVUWSRAFXSNL3N2KF4IVDOONNFBRP2G3622JJYCUYBCQE6",
            "STELLAR",
        )
        .await;

    assert!(result.is_ok());
    let monitoring_result = result.unwrap();
    assert_eq!(monitoring_result.score, 0);
    assert_eq!(monitoring_result.message, "Risk level is No Risk Detected");
    assert_eq!(
        monitoring_result.address,
        "GCGRZQ2OZWQVUWSRAFXSNL3N2KF4IVDOONNFBRP2G3622JJYCUYBCQE6"
    );
}

#[tokio::test]
async fn test_screen_address_with_risky_address() {
    let mock_server = MockServer::start();

    let response_payload = json!({
        "identifier": "GA223OFHVKVAH2NBXP4AURJRVJTSOVHGBMKJNL6GRJWNN4SARVGSITYG",
        "blockchain": 13,
        "blockchain_verbose": "Stellar",
        "type": null,
        "type_verbose": null,
        "total_incoming_value": "16.0000",
        "total_incoming_value_usd": "1.46",
        "total_outgoing_value": "11.1160",
        "total_outgoing_value_usd": "3.44",
        "balance": 0,
        "earliest_transaction_time": "2023-02-01T15:10:57Z",
        "latest_transaction_time": "2025-06-13T05:39:23Z",
        "risk_level": 5,
        "risk_level_verbose": "Critical",
        "created_at": "2025-08-14T08:53:33.346501Z",
        "updated_at": "2025-08-14T08:53:33.530132Z",
        "workspace": {
            "name": "Mykobo",
            "slug": "mykobo"
        },
        "originator": [
            {
                "tag_type_verbose": "Scam",
                "tag_subtype_verbose": "Fake service",
                "tag_name_verbose": "Reported Scam Stellar.expert",
                "total_value_usd": 1.46,
                "exposure_type": "direct"
            }
        ],
        "beneficiary": [],
        "tags": {
            "owner": {
                "tag_type_verbose": "Scam",
                "tag_subtype_verbose": "Fake service",
                "tag_name_verbose": "Reported Scam Stellar.expert"
            },
            "user": {}
        },
        "digital_assets": [
            {
                "name": "Stellar",
                "symbol": "XLM"
            }
        ],
        "custom_tags": [],
        "is_megahub": false,
        "customer_id": null
    });

    mock_server.mock(|when, then| {
        when.method(POST)
            .path("/api/v4.2/addresses/")
            .header("X-API-KEY", "test-api-key");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(response_payload);
    });

    let client = create_mock_client(&mock_server);
    let result = client
        .screen_address(
            "GA223OFHVKVAH2NBXP4AURJRVJTSOVHGBMKJNL6GRJWNN4SARVGSITYG",
            "PLATFORM",
        )
        .await;

    assert!(result.is_ok());
    let monitoring_result = result.unwrap();
    assert_eq!(monitoring_result.score, 5);
    assert_eq!(monitoring_result.message, "Risk level is Critical");
}

#[tokio::test]
async fn test_screen_address_with_solana_blockchain() {
    let mock_server = MockServer::start();

    let response_payload = json!({
        "identifier": "B2JAtKctzWLt4cegWpqBjRqABZDxSSBCNCXPP7Kyk24J",
        "blockchain": 24,
        "blockchain_verbose": "Solana",
        "type": null,
        "type_verbose": null,
        "total_incoming_value": "0.0000",
        "total_incoming_value_usd": "0.00",
        "total_outgoing_value": "0.0000",
        "total_outgoing_value_usd": "0.00",
        "balance": 0,
        "earliest_transaction_time": null,
        "latest_transaction_time": null,
        "risk_level": 0,
        "risk_level_verbose": "No Risk Detected",
        "created_at": "2025-11-21T17:50:39.693886Z",
        "updated_at": "2025-11-21T17:50:39.693900Z",
        "workspace": {
            "name": "Mykobo",
            "slug": "mykobo"
        },
        "originator": [],
        "beneficiary": [],
        "tags": {
            "owner": {},
            "user": {}
        },
        "digital_assets": [],
        "custom_tags": [],
        "is_megahub": false,
        "customer_id": null
    });

    mock_server.mock(|when, then| {
        when.method(POST)
            .path("/api/v4.2/addresses/")
            .header("X-API-KEY", "test-api-key");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(response_payload);
    });

    let client = create_mock_client(&mock_server);
    let result = client
        .screen_address("B2JAtKctzWLt4cegWpqBjRqABZDxSSBCNCXPP7Kyk24J", "SOLANA")
        .await;

    assert!(result.is_ok());
    let monitoring_result = result.unwrap();
    assert_eq!(monitoring_result.score, 0);
    assert_eq!(
        monitoring_result.address,
        "B2JAtKctzWLt4cegWpqBjRqABZDxSSBCNCXPP7Kyk24J"
    );
}

#[tokio::test]
async fn test_screen_address_returns_error_on_non_success_status() {
    let mock_server = MockServer::start();

    mock_server.mock(|when, then| {
        when.method(POST)
            .path("/api/v4.2/addresses/")
            .header("X-API-KEY", "test-api-key");
        then.status(401)
            .header("content-type", "application/json")
            .body(r#"{"error": "Unauthorized"}"#);
    });

    let client = create_mock_client(&mock_server);
    let result = client
        .screen_address(
            "GCGRZQ2OZWQVUWSRAFXSNL3N2KF4IVDOONNFBRP2G3622JJYCUYBCQE6",
            "STELLAR",
        )
        .await;

    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.message.contains("401"));
}

#[tokio::test]
async fn test_screen_address_returns_error_on_server_error() {
    let mock_server = MockServer::start();

    mock_server.mock(|when, then| {
        when.method(POST)
            .path("/api/v4.2/addresses/")
            .header("X-API-KEY", "test-api-key");
        then.status(500)
            .header("content-type", "application/json")
            .body(r#"{"error": "Internal Server Error"}"#);
    });

    let client = create_mock_client(&mock_server);
    let result = client
        .screen_address(
            "GCGRZQ2OZWQVUWSRAFXSNL3N2KF4IVDOONNFBRP2G3622JJYCUYBCQE6",
            "STELLAR",
        )
        .await;

    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.message.contains("500"));
}

#[test]
fn test_monitoring_result_from_address_screening_response() {
    let json_data = r#"
    {
        "identifier": "TEST_ADDRESS",
        "blockchain": 13,
        "blockchain_verbose": "Stellar",
        "type": null,
        "type_verbose": null,
        "total_incoming_value": "100.0000",
        "total_incoming_value_usd": "10.00",
        "total_outgoing_value": "50.0000",
        "total_outgoing_value_usd": "5.00",
        "balance": 123.45,
        "earliest_transaction_time": null,
        "latest_transaction_time": null,
        "risk_level": 3,
        "risk_level_verbose": "High",
        "created_at": "2025-01-01T00:00:00Z",
        "updated_at": "2025-01-01T00:00:00Z",
        "workspace": {
            "name": "Mykobo",
            "slug": "mykobo"
        },
        "originator": [],
        "beneficiary": [],
        "tags": {
            "owner": {},
            "user": {}
        },
        "digital_assets": [],
        "custom_tags": [],
        "is_megahub": false,
        "customer_id": null
    }
    "#;

    let response: AddressScreeningResponse = serde_json::from_str(json_data).unwrap();
    let result: MonitoringResult = response.into();

    assert_eq!(result.score, 3);
    assert_eq!(result.message, "Risk level is High");
    assert_eq!(result.address, "TEST_ADDRESS");
}

#[test]
fn test_address_screening_response_with_non_zero_balance() {
    let json_data = r#"
    {
        "identifier": "TEST_ADDRESS",
        "blockchain": 13,
        "blockchain_verbose": "Stellar",
        "type": null,
        "type_verbose": null,
        "total_incoming_value": "100.0000",
        "total_incoming_value_usd": "10.00",
        "total_outgoing_value": "50.0000",
        "total_outgoing_value_usd": "5.00",
        "balance": 12345.6789,
        "earliest_transaction_time": null,
        "latest_transaction_time": null,
        "risk_level": 0,
        "risk_level_verbose": "No Risk Detected",
        "created_at": "2025-01-01T00:00:00Z",
        "updated_at": "2025-01-01T00:00:00Z",
        "workspace": {
            "name": "Mykobo",
            "slug": "mykobo"
        },
        "originator": [],
        "beneficiary": [],
        "tags": {
            "owner": {},
            "user": {}
        },
        "digital_assets": [],
        "custom_tags": [],
        "is_megahub": false,
        "customer_id": null
    }
    "#;

    let response: AddressScreeningResponse = serde_json::from_str(json_data).unwrap();
    assert!((response.balance - 12345.6789).abs() < f64::EPSILON);
}
