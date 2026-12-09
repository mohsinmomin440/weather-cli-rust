//! Current weather conditions model and Open-Meteo DTO conversion.

use serde::Deserialize;

use crate::error::{AppResult, WeatherError};

/// Raw `current` JSON object returned by Open-Meteo `/v1/forecast`.
///
/// Fields are optional so missing or null JSON fields never cause abrupt
/// deserialization crashes; [`CurrentWeather::try_from`] validates core data.
#[derive(Debug, Clone, Deserialize)]
pub struct CurrentWeatherDto {
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub temperature_2m: Option<f64>,
    #[serde(default)]
    pub relative_humidity_2m: Option<u8>,
    #[serde(default)]
    pub apparent_temperature: Option<f64>,
    #[serde(default)]
    pub precipitation: Option<f64>,
    #[serde(default)]
    pub weather_code: Option<u16>,
    #[serde(default)]
    pub wind_speed_10m: Option<f64>,
    #[serde(default)]
    pub wind_direction_10m: Option<f64>,
    #[serde(default)]
    pub is_day: Option<u8>,
}

/// Validated current weather metrics displayed in the Current Weather panel.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrentWeather {
    pub temperature_c: f64,
    pub apparent_temperature_c: f64,
    pub humidity_percent: u8,
    pub wind_speed_kmh: f64,
    pub wind_direction_deg: Option<f64>,
    pub precipitation_mm: f64,
    pub weather_code: u16,
    pub is_day: bool,
    pub observed_at: String,
}

impl TryFrom<CurrentWeatherDto> for CurrentWeather {
    type Error = WeatherError;

    fn try_from(dto: CurrentWeatherDto) -> AppResult<Self> {
        let temperature_c = dto.temperature_2m.ok_or_else(|| {
            WeatherError::Parse("current temperature (`temperature_2m`) is missing".to_string())
        })?;

        let weather_code = dto.weather_code.ok_or_else(|| {
            WeatherError::Parse("current weather code (`weather_code`) is missing".to_string())
        })?;

        Ok(Self {
            temperature_c,
            apparent_temperature_c: dto.apparent_temperature.unwrap_or(temperature_c),
            humidity_percent: dto.relative_humidity_2m.unwrap_or(0).min(100),
            wind_speed_kmh: dto.wind_speed_10m.unwrap_or(0.0).max(0.0),
            wind_direction_deg: dto.wind_direction_10m,
            precipitation_mm: dto.precipitation.unwrap_or(0.0).max(0.0),
            weather_code,
            is_day: dto.is_day.unwrap_or(1) != 0,
            observed_at: dto.time.unwrap_or_else(|| "Live".to_string()),
        })
    }
}
