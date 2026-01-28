use serde::Deserialize;

/// Normalized geolocation response that both providers convert to
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GeolocationResponse {
    pub ip_address: Option<String>,
    pub country_code: Option<String>,
    pub country_name: Option<String>,
    pub region_name: Option<String>,
    pub city: Option<String>,
    pub zip_code: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub timezone: Option<String>,
    pub isp: Option<String>,
    pub organization: Option<String>,
    pub asn: Option<String>,
    pub is_proxy: bool,
}

/// Response from freeipapi.com
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct FreeIpApiResponse {
    pub asn: Option<String>,
    pub asn_organization: Option<String>,
    pub capital: Option<String>,
    pub city_name: Option<String>,
    pub continent: Option<String>,
    pub continent_code: Option<String>,
    pub country_code: Option<String>,
    pub country_name: Option<String>,
    pub currencies: Vec<String>,
    pub ip_address: Option<String>,
    pub ip_version: Option<u8>,
    pub is_proxy: bool,
    pub languages: Vec<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub phone_codes: Vec<u16>,
    pub region_name: Option<String>,
    pub time_zones: Vec<String>,
    pub zip_code: Option<String>,
}

impl From<FreeIpApiResponse> for GeolocationResponse {
    fn from(resp: FreeIpApiResponse) -> Self {
        GeolocationResponse {
            ip_address: resp.ip_address,
            country_code: resp.country_code,
            country_name: resp.country_name,
            region_name: resp.region_name,
            city: resp.city_name,
            zip_code: resp.zip_code,
            latitude: resp.latitude,
            longitude: resp.longitude,
            timezone: resp.time_zones.first().cloned(),
            isp: None,
            organization: resp.asn_organization.clone(),
            asn: resp.asn,
            is_proxy: resp.is_proxy,
        }
    }
}

/// Response from ip-api.com
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct IpApiResponse {
    pub query: Option<String>,
    pub status: Option<String>,
    pub message: Option<String>,
    pub country: Option<String>,
    #[serde(rename = "countryCode")]
    pub country_code: Option<String>,
    pub region: Option<String>,
    #[serde(rename = "regionName")]
    pub region_name: Option<String>,
    pub city: Option<String>,
    pub zip: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub timezone: Option<String>,
    pub isp: Option<String>,
    pub org: Option<String>,
    #[serde(rename = "as")]
    pub as_info: Option<String>,
    #[serde(default)]
    pub proxy: bool,
}

impl From<IpApiResponse> for GeolocationResponse {
    fn from(resp: IpApiResponse) -> Self {
        GeolocationResponse {
            ip_address: resp.query,
            country_code: resp.country_code,
            country_name: resp.country,
            region_name: resp.region_name,
            city: resp.city,
            zip_code: resp.zip,
            latitude: resp.lat,
            longitude: resp.lon,
            timezone: resp.timezone,
            isp: resp.isp,
            organization: resp.org,
            asn: resp.as_info,
            is_proxy: resp.proxy,
        }
    }
}
