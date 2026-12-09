//! High-level weather orchestration combining geocoding and forecast retrieval.

use chrono::Local;

use crate::api::build_http_client;
use crate::api::geocoding::GeocodingClient;
use crate::api::weather::WeatherClient;
use crate::config::AppConfig;
use crate::error::AppResult;
use crate::models::{Location, WeatherReport};

/// Coordinates city geocoding and forecast fetching using a shared HTTP client pool.
#[derive(Debug, Clone)]
pub struct WeatherService {
    geocoding: GeocodingClient,
    weather: WeatherClient,
}

impl WeatherService {
    /// Creates a new [`WeatherService`] from [`AppConfig`].
    pub fn new(config: &AppConfig) -> AppResult<Self> {
        let http = build_http_client(config.request_timeout, config.connect_timeout)?;
        Ok(Self {
            geocoding: GeocodingClient::new(http.clone(), config.geocoding_url.clone()),
            weather: WeatherClient::new(http, config.weather_url.clone(), config.forecast_days),
        })
    }

    /// Resolves `city` to coordinates and fetches current weather + 5-day forecast.
    pub async fn get_weather_for_city(&self, city: &str) -> AppResult<WeatherReport> {
        let location = self.geocoding.search_city(city).await?;
        self.refresh_weather(&location).await
    }

    /// Refreshes weather data for an already resolved [`Location`] without re-geocoding.
    pub async fn refresh_weather(&self, location: &Location) -> AppResult<WeatherReport> {
        let (timezone_label, current, forecast) = self.weather.fetch_weather(location).await?;
        Ok(WeatherReport {
            location: location.clone(),
            timezone_label,
            current,
            forecast,
            fetched_at: Local::now(),
        })
    }
}
