use httpmock::prelude::*;
use mykobo_ext_rs::geolocation::{FreeIpApiClient, GeoLocatorConfig, IpApiClient};
use serde_json::json;

#[tokio::test]
async fn test_free_ip_api_returns_geolocation_response() {
    let mock_server = MockServer::start();
    let free_ip_data = json!({
        "asn": "29614",
        "asnOrganization": "VODAFONE GHANA AS INTERNATIONAL TRANSIT",
        "capital": "Accra",
        "cityName": "Accra (Kpeshie)",
        "continent": "Africa",
        "continentCode": "AF",
        "countryCode": "GH",
        "countryName": "Ghana",
        "currencies": [
            "GHS"
        ],
        "ipAddress": "102.176.41.169",
        "ipVersion": 4,
        "isProxy": false,
        "languages": [
            "en"
        ],
        "latitude": 5.59966,
        "longitude": -0.176387,
        "phoneCodes": [
            233
        ],
        "regionName": "Greater Accra",
        "timeZones": [
            "Africa/Accra"
        ],
        "zipCode": "-"
    });

    let client = FreeIpApiClient::new(GeoLocatorConfig {
        host: format!("http://{}", mock_server.address()),
        path: "/api/json/".to_string(),
    });

    mock_server.mock(|when, then| {
        when.method(GET).path("/api/json/102.176.41.169");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!(free_ip_data));
    });

    let response = client.geolocate("102.176.41.169").await;
    assert!(response.is_ok());
    let locator_response = response.unwrap();
    assert_eq!(locator_response.country_code, Some("GH".to_string()));
    assert_eq!(locator_response.city, Some("Accra (Kpeshie)".to_string()));
    assert_eq!(locator_response.timezone, Some("Africa/Accra".to_string()));
}

#[tokio::test]
async fn test_ip_api_returns_geolocation_response() {
    let mock_server = MockServer::start();
    let ip_api_data = json!({
        "query": "162.120.215.66",
        "status": "success",
        "country": "Italy",
        "countryCode": "IT",
        "region": "72",
        "regionName": "Campania",
        "city": "Acerra",
        "zip": "80011",
        "lat": 40.9499,
        "lon": 14.3706,
        "timezone": "Europe/Rome",
        "isp": "Google LLC",
        "org": "Google One Services",
        "as": "AS15169 Google LLC",
        "proxy": false
    });

    let client = IpApiClient::new(GeoLocatorConfig {
        host: format!("http://{}", mock_server.address()),
        path: "/json/".to_string(),
    });

    mock_server.mock(|when, then| {
        when.method(GET)
            .path("/json/162.120.215.66")
            .query_param("fields", "status,message,country,countryCode,region,regionName,city,zip,lat,lon,timezone,isp,org,as,proxy,query");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(json!(ip_api_data));
    });

    let response = client.geolocate("162.120.215.66").await;
    assert!(response.is_ok());
    let locator_response = response.unwrap();
    assert_eq!(locator_response.country_code, Some("IT".to_string()));
    assert_eq!(locator_response.city, Some("Acerra".to_string()));
    assert_eq!(locator_response.timezone, Some("Europe/Rome".to_string()));
    assert_eq!(locator_response.isp, Some("Google LLC".to_string()));
    assert_eq!(
        locator_response.ip_address,
        Some("162.120.215.66".to_string())
    );
}

#[tokio::test]
async fn test_free_ip_api_returns_error_on_non_200_response() {
    let mock_server = MockServer::start();

    let error_response = json!({
        "status": "fail",
        "message": "invalid query"
    });

    let client = FreeIpApiClient::new(GeoLocatorConfig {
        host: format!("http://{}", mock_server.address()),
        path: "/api/json/".to_string(),
    });

    mock_server.mock(|when, then| {
        when.method(GET).path("/api/json/invalid-ip");
        then.status(400)
            .header("content-type", "application/json")
            .json_body(error_response);
    });

    let response = client.geolocate("invalid-ip").await;
    assert!(response.is_err());
    let error = response.unwrap_err();
    assert_eq!(error.message, "invalid query");
}

#[tokio::test]
async fn test_free_ip_api_returns_error_on_rate_limit() {
    let mock_server = MockServer::start();

    let error_response = json!({
        "status": "fail",
        "message": "Rate limit exceeded. Please wait before making more requests."
    });

    let client = FreeIpApiClient::new(GeoLocatorConfig {
        host: format!("http://{}", mock_server.address()),
        path: "/api/json/".to_string(),
    });

    mock_server.mock(|when, then| {
        when.method(GET).path("/api/json/8.8.8.8");
        then.status(429)
            .header("content-type", "application/json")
            .json_body(error_response);
    });

    let response = client.geolocate("8.8.8.8").await;
    assert!(response.is_err());
    let error = response.unwrap_err();
    assert!(error.message.contains("Rate limit"));
}

#[tokio::test]
async fn test_free_ip_api_returns_error_on_server_error() {
    let mock_server = MockServer::start();

    let error_response = json!({
        "status": "fail",
        "message": "Internal server error"
    });

    let client = FreeIpApiClient::new(GeoLocatorConfig {
        host: format!("http://{}", mock_server.address()),
        path: "/api/json/".to_string(),
    });

    mock_server.mock(|when, then| {
        when.method(GET).path("/api/json/8.8.8.8");
        then.status(500)
            .header("content-type", "application/json")
            .json_body(error_response);
    });

    let response = client.geolocate("8.8.8.8").await;
    assert!(response.is_err());
}

#[tokio::test]
async fn test_free_ip_api_handles_negative_coordinates() {
    let mock_server = MockServer::start();

    let response_data = json!({
        "asn": "12345",
        "asnOrganization": "Test ISP",
        "capital": "Buenos Aires",
        "cityName": "Buenos Aires",
        "continent": "South America",
        "continentCode": "SA",
        "countryCode": "AR",
        "countryName": "Argentina",
        "currencies": ["ARS"],
        "ipAddress": "181.0.0.1",
        "ipVersion": 4,
        "isProxy": false,
        "languages": ["es"],
        "latitude": -34.6037,
        "longitude": -58.3816,
        "phoneCodes": [54],
        "regionName": "Buenos Aires",
        "timeZones": ["America/Argentina/Buenos_Aires"],
        "zipCode": "1000"
    });

    let client = FreeIpApiClient::new(GeoLocatorConfig {
        host: format!("http://{}", mock_server.address()),
        path: "/api/json/".to_string(),
    });

    mock_server.mock(|when, then| {
        when.method(GET).path("/api/json/181.0.0.1");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(response_data);
    });

    let response = client.geolocate("181.0.0.1").await;
    assert!(response.is_ok());
    let locator_response = response.unwrap();
    assert_eq!(locator_response.latitude, Some(-34.6037));
    assert_eq!(locator_response.longitude, Some(-58.3816));
    assert_eq!(locator_response.country_code, Some("AR".to_string()));
}

#[tokio::test]
async fn test_ip_api_returns_error_on_non_200_response() {
    let mock_server = MockServer::start();

    let error_response = json!({
        "status": "fail",
        "message": "invalid query"
    });

    let client = IpApiClient::new(GeoLocatorConfig {
        host: format!("http://{}", mock_server.address()),
        path: "/json/".to_string(),
    });

    mock_server.mock(|when, then| {
        when.method(GET)
            .path("/json/invalid-ip")
            .query_param("fields", "status,message,country,countryCode,region,regionName,city,zip,lat,lon,timezone,isp,org,as,proxy,query");
        then.status(400)
            .header("content-type", "application/json")
            .json_body(error_response);
    });

    let response = client.geolocate("invalid-ip").await;
    assert!(response.is_err());
}

#[tokio::test]
async fn test_ip_api_handles_negative_coordinates() {
    let mock_server = MockServer::start();

    let response_data = json!({
        "query": "181.0.0.1",
        "status": "success",
        "country": "Argentina",
        "countryCode": "AR",
        "region": "C",
        "regionName": "Buenos Aires",
        "city": "Buenos Aires",
        "zip": "1000",
        "lat": -34.6037,
        "lon": -58.3816,
        "timezone": "America/Argentina/Buenos_Aires",
        "isp": "Test ISP",
        "org": "Test Org",
        "as": "AS12345 Test ISP",
        "proxy": true
    });

    let client = IpApiClient::new(GeoLocatorConfig {
        host: format!("http://{}", mock_server.address()),
        path: "/json/".to_string(),
    });

    mock_server.mock(|when, then| {
        when.method(GET)
            .path("/json/181.0.0.1")
            .query_param("fields", "status,message,country,countryCode,region,regionName,city,zip,lat,lon,timezone,isp,org,as,proxy,query");
        then.status(200)
            .header("content-type", "application/json")
            .json_body(response_data);
    });

    let response = client.geolocate("181.0.0.1").await;
    assert!(response.is_ok());
    let locator_response = response.unwrap();
    assert_eq!(locator_response.latitude, Some(-34.6037));
    assert_eq!(locator_response.longitude, Some(-58.3816));
    assert_eq!(locator_response.country_code, Some("AR".to_string()));
    assert_eq!(locator_response.isp, Some("Test ISP".to_string()));
    assert!(locator_response.is_proxy);
}
