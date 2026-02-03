pub mod models;

use crate::Error;
use models::{FreeIpApiResponse, GeolocationResponse, IpApiResponse};
use reqwest::{Method, StatusCode};
use tracing::info;

#[derive(Debug, Clone)]
pub struct GeoLocatorConfig {
    pub host: String,
    pub path: String,
}

pub trait Geolocator {
    fn geolocate(&self, ip: &str) -> impl Future<Output = Result<GeolocationResponse, Error>>;
}

/// Client for freeipapi.com
pub struct FreeIpApiClient {
    config: GeoLocatorConfig,
}

impl FreeIpApiClient {
    pub fn new(config: GeoLocatorConfig) -> Self {
        FreeIpApiClient { config }
    }

    pub async fn geolocate(&self, ip: &str) -> Result<GeolocationResponse, Error> {
        let url = format!("{}{}{ip}", self.config.host, self.config.path);
        info!("Geolocating IP with freeipapi: {url}");
        let client = reqwest::Client::new();
        match client
            .request(Method::GET, url)
            .header("Accept", "Application/Json")
            .send()
            .await
        {
            Ok(response) if response.status() == StatusCode::OK => {
                let resp: FreeIpApiResponse = response.json().await?;
                Ok(resp.into())
            }
            Ok(response) => {
                let text = response.text().await?;
                let error: Error = serde_json::from_str(&text)?;
                Err(error)
            }
            Err(e) => Err(Error::from(e)),
        }
    }
}

impl Geolocator for FreeIpApiClient {
    fn geolocate(
        &self,
        ip: &str,
    ) -> impl std::future::Future<Output = Result<GeolocationResponse, Error>> {
        self.geolocate(ip)
    }
}

/// Client for ip-api.com
pub struct IpApiClient {
    config: GeoLocatorConfig,
}

impl IpApiClient {
    pub fn new(config: GeoLocatorConfig) -> Self {
        IpApiClient { config }
    }

    pub async fn geolocate(&self, ip: &str) -> Result<GeolocationResponse, Error> {
        let url = format!("{}{}{ip}", self.config.host, self.config.path);
        info!("Geolocating IP with ip-api: {url}");
        let client = reqwest::Client::new();
        let fields = "status,message,country,countryCode,region,regionName,city,zip,lat,lon,timezone,isp,org,as,proxy,query";
        match client
            .request(Method::GET, url)
            .query(&[("fields", fields)])
            .header("Accept", "Application/Json")
            .send()
            .await
        {
            Ok(response) if response.status() == StatusCode::OK => {
                let resp: IpApiResponse = response.json().await?;
                Ok(resp.into())
            }
            Ok(response) => {
                let text = response.text().await?;
                let error: Error = serde_json::from_str(&text)?;
                Err(error)
            }
            Err(e) => Err(Error::from(e)),
        }
    }
}

impl Geolocator for IpApiClient {
    fn geolocate(
        &self,
        ip: &str,
    ) -> impl std::future::Future<Output = Result<GeolocationResponse, Error>> {
        self.geolocate(ip)
    }
}

/// Backwards-compatible alias for FreeIpApiClient
pub type GeoLocatorClient = FreeIpApiClient;

/// Composite geolocator that tries multiple providers with fallback
pub struct CompositeGeolocator {
    primary: IpApiClient,
    fallback: FreeIpApiClient,
}

impl CompositeGeolocator {
    pub fn new(primary: IpApiClient, fallback: FreeIpApiClient) -> Self {
        CompositeGeolocator { primary, fallback }
    }

    pub async fn geolocate(&self, ip: &str) -> Result<GeolocationResponse, Error> {
        match self.primary.geolocate(ip).await {
            Ok(response) => Ok(response),
            Err(e) => {
                info!("Primary geolocator failed: {e}, trying fallback");
                self.fallback.geolocate(ip).await
            }
        }
    }
}

impl Geolocator for CompositeGeolocator {
    fn geolocate(
        &self,
        ip: &str,
    ) -> impl std::future::Future<Output = Result<GeolocationResponse, Error>> {
        self.geolocate(ip)
    }
}
