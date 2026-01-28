use mykobo_ext_rs::Error;
use mykobo_ext_rs::geolocation::models::{FreeIpApiResponse, GeolocationResponse, IpApiResponse};
use pretty_assertions::assert_eq;

#[test]
fn test_empty_free_ip_api_response_deserialisation() {
    let json_data = r#"
    {
        "asn": null,
        "asnOrganization": null,
        "capital": null,
        "cityName": null,
        "continent": null,
        "continentCode": null,
        "countryCode": null,
        "countryName": null,
        "currencies": [],
        "ipAddress": null,
        "ipVersion": null,
        "isProxy": true,
        "languages": [],
        "latitude": null,
        "longitude": null,
        "phoneCodes": [],
        "regionName": null,
        "timeZones": [],
        "zipCode": "412415"
    }"#;

    let deserialized = serde_json::from_str::<FreeIpApiResponse>(json_data);
    assert!(deserialized.is_ok());
    let response = deserialized.unwrap();
    assert_eq!(response.zip_code, Some("412415".to_string()))
}

#[test]
fn test_free_ip_api_response_deserialisation() {
    let json_data = r#"
    {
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
    }"#;

    let deserialized = serde_json::from_str::<FreeIpApiResponse>(json_data);
    assert!(deserialized.is_ok());
    let response = deserialized.unwrap();
    assert!(!response.is_proxy);
    assert_eq!(response.country_code, Some("GH".to_string()));
    assert_eq!(response.zip_code, Some("-".to_string()));
}

#[test]
fn test_error_deserialisation() {
    let json_data = r#"
    {
        "status":"fail",
        "message":"SSL unavailable for this endpoint, order a key at https://members.ip-api.com/"
    }"#;

    let deserialized = serde_json::from_str::<Error>(json_data);
    assert!(deserialized.is_ok());

    let error = deserialized.unwrap();
    assert_eq!(
        error.message,
        "SSL unavailable for this endpoint, order a key at https://members.ip-api.com/".to_string()
    );

    assert_eq!(
        "SSL unavailable for this endpoint, order a key at https://members.ip-api.com/",
        error.to_string()
    );
}

#[test]
fn test_error_deserialisation_ie() {
    let json_data = r#"
   {
      "ipVersion": 4,
      "ipAddress": "50.7.4.149",
      "latitude": 53.3183,
      "longitude": -6.4404,
      "countryName": "Ireland",
      "countryCode": "IE",
      "capital": "Dublin",
      "phoneCodes": [
        353
      ],
      "timeZones": [
        "Europe/Dublin"
      ],
      "zipCode": "22",
      "cityName": "Saggart (Kilcarbery)",
      "regionName": "Leinster",
      "continent": "Europe",
      "continentCode": "EU",
      "currencies": [
        "EUR"
      ],
      "languages": [
        "ga",
        "en"
      ],
      "asn": "30058",
      "asnOrganization": "FDCservers.net",
      "isProxy": false
    }
   "#;

    let deserialized = serde_json::from_str::<FreeIpApiResponse>(json_data);
    assert!(deserialized.is_ok());
}

#[test]
fn test_ip_api_response_deserialisation() {
    let json_data = r#"
    {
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
        "as": "AS15169 Google LLC"
    }"#;

    let deserialized = serde_json::from_str::<IpApiResponse>(json_data);
    assert!(deserialized.is_ok());
    let response = deserialized.unwrap();
    assert_eq!(response.query, Some("162.120.215.66".to_string()));
    assert_eq!(response.country_code, Some("IT".to_string()));
    assert_eq!(response.city, Some("Acerra".to_string()));
    assert_eq!(response.lat, Some(40.9499));
    assert_eq!(response.lon, Some(14.3706));
    assert_eq!(response.isp, Some("Google LLC".to_string()));
}

#[test]
fn test_ip_api_response_converts_to_geolocation_response() {
    let ip_api_response = IpApiResponse {
        query: Some("162.120.215.66".to_string()),
        status: Some("success".to_string()),
        message: None,
        country: Some("Italy".to_string()),
        country_code: Some("IT".to_string()),
        region: Some("72".to_string()),
        region_name: Some("Campania".to_string()),
        city: Some("Acerra".to_string()),
        zip: Some("80011".to_string()),
        lat: Some(40.9499),
        lon: Some(14.3706),
        timezone: Some("Europe/Rome".to_string()),
        isp: Some("Google LLC".to_string()),
        org: Some("Google One Services".to_string()),
        as_info: Some("AS15169 Google LLC".to_string()),
        proxy: false,
    };

    let geo_response: GeolocationResponse = ip_api_response.into();
    assert_eq!(geo_response.ip_address, Some("162.120.215.66".to_string()));
    assert_eq!(geo_response.country_code, Some("IT".to_string()));
    assert_eq!(geo_response.country_name, Some("Italy".to_string()));
    assert_eq!(geo_response.city, Some("Acerra".to_string()));
    assert_eq!(geo_response.latitude, Some(40.9499));
    assert_eq!(geo_response.longitude, Some(14.3706));
    assert_eq!(geo_response.timezone, Some("Europe/Rome".to_string()));
    assert_eq!(geo_response.isp, Some("Google LLC".to_string()));
}

#[test]
fn test_free_ip_api_response_converts_to_geolocation_response() {
    let free_ip_response = FreeIpApiResponse {
        ip_address: Some("102.176.41.169".to_string()),
        country_code: Some("GH".to_string()),
        country_name: Some("Ghana".to_string()),
        city_name: Some("Accra".to_string()),
        region_name: Some("Greater Accra".to_string()),
        zip_code: Some("-".to_string()),
        latitude: Some(5.59966),
        longitude: Some(-0.176387),
        time_zones: vec!["Africa/Accra".to_string()],
        asn: Some("29614".to_string()),
        asn_organization: Some("VODAFONE GHANA".to_string()),
        ..Default::default()
    };

    let geo_response: GeolocationResponse = free_ip_response.into();
    assert_eq!(geo_response.ip_address, Some("102.176.41.169".to_string()));
    assert_eq!(geo_response.country_code, Some("GH".to_string()));
    assert_eq!(geo_response.country_name, Some("Ghana".to_string()));
    assert_eq!(geo_response.city, Some("Accra".to_string()));
    assert_eq!(geo_response.latitude, Some(5.59966));
    assert_eq!(geo_response.longitude, Some(-0.176387));
    assert_eq!(geo_response.timezone, Some("Africa/Accra".to_string()));
    assert_eq!(
        geo_response.organization,
        Some("VODAFONE GHANA".to_string())
    );
}
