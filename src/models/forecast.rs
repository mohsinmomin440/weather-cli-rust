//! Five-day forecast models and combined WeatherReport container.

use chrono::{DateTime, Local};
use serde::Deserialize;

use crate::error::{AppResult, WeatherError};
use crate::models::{CurrentWeather, CurrentWeatherDto, Location};

/// Top-level JSON response from Open-Meteo `/v1/forecast`.
#[derive(Debug, Clone, Deserialize)]
pub struct WeatherApiResponse {
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub timezone_abbreviation: Option<String>,
    #[serde(default)]
    pub current: Option<CurrentWeatherDto>,
    #[serde(default)]
    pub daily: Option<DailyForecastDto>,
}

/// Column-oriented `daily` arrays returned by Open-Meteo `/v1/forecast`.
#[derive(Debug, Clone, Deserialize)]
pub struct DailyForecastDto {
    #[serde(default)]
    pub time: Vec<String>,
    #[serde(default)]
    pub weather_code: Vec<Option<u16>>,
    #[serde(default)]
    pub temperature_2m_max: Vec<Option<f64>>,
    #[serde(default)]
    pub temperature_2m_min: Vec<Option<f64>>,
    #[serde(default)]
    pub precipitation_probability_max: Vec<Option<u8>>,
    #[serde(default)]
    pub wind_speed_10m_max: Vec<Option<f64>>,
    #[serde(default)]
    pub sunrise: Vec<Option<String>>,
    #[serde(default)]
    pub sunset: Vec<Option<String>>,
    #[serde(default)]
    pub uv_index_max: Vec<Option<f64>>,
}

/// Forecast summary for a single calendar day.
#[derive(Debug, Clone, PartialEq)]
pub struct DailyForecast {
    pub date: String,
    pub weather_code: u16,
    pub temp_max_c: f64,
    pub temp_min_c: f64,
    pub precipitation_probability: u8,
    pub wind_speed_max_kmh: f64,
    pub sunrise: Option<String>,
    pub sunset: Option<String>,
    pub uv_index_max: Option<f64>,
}

/// Complete weather snapshot rendered on the dashboard.
#[derive(Debug, Clone)]
pub struct WeatherReport {
    pub location: Location,
    pub timezone_label: String,
    pub current: CurrentWeather,
    pub forecast: Vec<DailyForecast>,
    pub fetched_at: DateTime<Local>,
}

impl DailyForecastDto {
    /// Converts Open-Meteo's parallel daily arrays into a list of [`DailyForecast`] cards.
    ///
    /// Handles missing or null entries safely and limits output to `max_days`.
    pub fn into_daily_forecasts(self, max_days: usize) -> AppResult<Vec<DailyForecast>> {
        if self.time.is_empty() {
            return Err(WeatherError::Parse(
                "5-day forecast dates are missing from API response".to_string(),
            ));
        }

        let count = self.time.len().min(max_days);
        let mut days = Vec::with_capacity(count);

        for idx in 0..count {
            let date = self.time[idx].clone();
            let temp_max_c = self
                .temperature_2m_max
                .get(idx)
                .copied()
                .flatten()
                .ok_or_else(|| {
                    WeatherError::Parse(format!("missing max temperature for forecast day {date}"))
                })?;

            let temp_min_c = self
                .temperature_2m_min
                .get(idx)
                .copied()
                .flatten()
                .unwrap_or(temp_max_c);

            let weather_code = self.weather_code.get(idx).copied().flatten().unwrap_or(0);

            let precipitation_probability = self
                .precipitation_probability_max
                .get(idx)
                .copied()
                .flatten()
                .unwrap_or(0)
                .min(100);

            let wind_speed_max_kmh = self
                .wind_speed_10m_max
                .get(idx)
                .copied()
                .flatten()
                .unwrap_or(0.0)
                .max(0.0);

            let sunrise = self.sunrise.get(idx).and_then(|s| s.clone());
            let sunset = self.sunset.get(idx).and_then(|s| s.clone());
            let uv_index_max = self
                .uv_index_max
                .get(idx)
                .copied()
                .flatten()
                .map(|uv| uv.max(0.0));

            days.push(DailyForecast {
                date,
                weather_code,
                temp_max_c,
                temp_min_c,
                precipitation_probability,
                wind_speed_max_kmh,
                sunrise,
                sunset,
                uv_index_max,
            });
        }

        Ok(days)
    }
}

impl WeatherApiResponse {
    /// Extracts validated current weather and 5-day forecast entries from the API response.
    pub fn into_weather_parts(
        self,
        max_days: usize,
    ) -> AppResult<(String, CurrentWeather, Vec<DailyForecast>)> {
        let timezone_label = self
            .timezone_abbreviation
            .or(self.timezone)
            .unwrap_or_else(|| "Local".to_string());

        let current_dto = self.current.ok_or_else(|| {
            WeatherError::Parse("current weather block is missing from API response".to_string())
        })?;
        let current = CurrentWeather::try_from(current_dto)?;

        let daily_dto = self.daily.ok_or_else(|| {
            WeatherError::Parse("daily forecast block is missing from API response".to_string())
        })?;
        let forecast = daily_dto.into_daily_forecasts(max_days)?;

        Ok((timezone_label, current, forecast))
    }
}
