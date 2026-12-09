//! Open-Meteo Weather Forecast API client (`/v1/forecast`).

use crate::api::execute_json_request;
use crate::error::AppResult;
use crate::models::{CurrentWeather, DailyForecast, Location, WeatherApiResponse};

const CURRENT_FIELDS: &str = "temperature_2m,relative_humidity_2m,apparent_temperature,precipitation,weather_code,wind_speed_10m,wind_direction_10m,is_day";
const DAILY_FIELDS: &str = "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,wind_speed_10m_max,sunrise,sunset,uv_index_max";

/// Asynchronous client for fetching current conditions and a 5-day forecast.
#[derive(Debug, Clone)]
pub struct WeatherClient {
    http: reqwest::Client,
    base_url: String,
    forecast_days: u8,
}

impl WeatherClient {
    /// Creates a new `WeatherClient` sharing an existing `reqwest::Client`.
    #[must_use]
    pub fn new(http: reqwest::Client, base_url: impl Into<String>, forecast_days: u8) -> Self {
        Self {
            http,
            base_url: base_url.into(),
            forecast_days: forecast_days.max(1),
        }
    }

    /// Fetches real-time weather and daily forecast data for the given [`Location`].
    pub async fn fetch_weather(
        &self,
        location: &Location,
    ) -> AppResult<(String, CurrentWeather, Vec<DailyForecast>)> {
        let lat = format!("{:.4}", location.latitude);
        let lon = format!("{:.4}", location.longitude);
        let days = self.forecast_days.to_string();

        let request = self.http.get(&self.base_url).query(&[
            ("latitude", lat.as_str()),
            ("longitude", lon.as_str()),
            ("current", CURRENT_FIELDS),
            ("daily", DAILY_FIELDS),
            ("timezone", "auto"),
            ("forecast_days", days.as_str()),
        ]);

        let payload: WeatherApiResponse =
            execute_json_request(request, "Open-Meteo forecast API").await?;

        payload.into_weather_parts(usize::from(self.forecast_days))
    }
}
