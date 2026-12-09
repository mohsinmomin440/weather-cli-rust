//! Input validation and human-friendly formatting utilities.

use chrono::NaiveDate;

use crate::config::{MAX_CITY_INPUT_LEN, TemperatureUnit};
use crate::error::{AppResult, WeatherError};

/// Validates and normalizes a city search query entered by the user.
///
/// Rules:
/// - Must not be empty or whitespace-only.
/// - Must not exceed [`MAX_CITY_INPUT_LEN`] characters.
/// - Must contain at least one alphabetic character (rejects numbers/symbols only).
/// - Allows Unicode letters, spaces, hyphens, apostrophes, periods, and commas.
pub fn validate_city_name(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(WeatherError::Validation(
            "Please enter a city name before searching.".to_string(),
        ));
    }

    let char_count = trimmed.chars().count();
    if char_count > MAX_CITY_INPUT_LEN {
        return Err(WeatherError::Validation(format!(
            "City name is too long (maximum {MAX_CITY_INPUT_LEN} characters)."
        )));
    }

    let mut has_letter = false;
    for ch in trimmed.chars() {
        if ch.is_alphabetic() {
            has_letter = true;
        } else if ch.is_whitespace() || matches!(ch, '-' | '\'' | '.' | ',') {
            // Allowed city punctuation and spacing.
        } else {
            return Err(WeatherError::Validation(
                "City name contains unsupported characters. Use letters, spaces, '-', '.', or ','."
                    .to_string(),
            ));
        }
    }

    if !has_letter {
        return Err(WeatherError::Validation(
            "City name must include letters (for example: Keshod, Ahmedabad, New York)."
                .to_string(),
        ));
    }

    // Collapse repeated internal spaces so queries look clean in UI & API requests.
    let normalized = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(normalized)
}

/// Formats a temperature in Celsius with one decimal place (e.g. `29.4°C`).
#[must_use]
pub fn format_temperature(temp_c: f64) -> String {
    format_temperature_mode(temp_c, false)
}

/// Formats a temperature in ASCII-safe Celsius (`29.4 C`) or Unicode (`29.4°C`).
#[must_use]
pub fn format_temperature_mode(temp_c: f64, ascii: bool) -> String {
    format_temperature_with_unit(temp_c, TemperatureUnit::Celsius, ascii)
}

/// Formats a Celsius input temperature in the selected [`TemperatureUnit`].
#[must_use]
pub fn format_temperature_with_unit(temp_c: f64, unit: TemperatureUnit, ascii: bool) -> String {
    let value = match unit {
        TemperatureUnit::Celsius => temp_c,
        TemperatureUnit::Fahrenheit => celsius_to_fahrenheit(temp_c),
    };
    let clean = if value.abs() < 0.05 { 0.0 } else { value };
    let suffix = unit.label(ascii);
    if ascii {
        format!("{clean:.1} {suffix}")
    } else {
        format!("{clean:.1}{suffix}")
    }
}

/// Converts Celsius to Fahrenheit.
#[must_use]
pub fn celsius_to_fahrenheit(temp_c: f64) -> f64 {
    (temp_c * 9.0 / 5.0) + 32.0
}

/// Formats wind speed in kilometers per hour (e.g. `14.2 km/h`).
#[must_use]
pub fn format_wind_speed(kmh: f64) -> String {
    format!("{:.1} km/h", kmh.max(0.0))
}

/// Maps meteorological wind azimuth degrees (`0`–`360`) to an 8-point compass direction.
#[must_use]
pub fn wind_compass_direction(degrees: f64) -> &'static str {
    const DIRECTIONS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let normalized = degrees.rem_euclid(360.0);
    let idx = ((normalized + 22.5) / 45.0).floor() as usize % DIRECTIONS.len();
    DIRECTIONS[idx]
}

/// Formats wind speed along with optional compass direction (e.g. `14.2 km/h (NW)`).
#[must_use]
pub fn format_wind_with_direction(kmh: f64, direction_deg: Option<f64>) -> String {
    let base = format_wind_speed(kmh);
    match direction_deg {
        Some(deg) => format!("{base} ({})", wind_compass_direction(deg)),
        None => base,
    }
}

/// Formats relative humidity percentage (e.g. `48%`).
#[must_use]
pub fn format_humidity(percent: u8) -> String {
    format!("{}%", percent.min(100))
}

/// Formats precipitation depth in millimeters (e.g. `0.0 mm`).
#[must_use]
pub fn format_precipitation(mm: f64) -> String {
    format!("{:.1} mm", mm.max(0.0))
}

/// Formats daily rain probability percentage (e.g. `25%`).
#[must_use]
pub fn format_rain_probability(percent: u8) -> String {
    format!("{}%", percent.min(100))
}

/// Formats an ISO datetime string (e.g. `2026-12-09T07:08`) into `07:08`.
#[must_use]
pub fn format_sun_time(iso_datetime: Option<&str>) -> String {
    match iso_datetime {
        Some(raw) => {
            if let Some((_, time_part)) = raw.split_once('T') {
                time_part.chars().take(5).collect()
            } else {
                raw.to_string()
            }
        }
        None => "--:--".to_string(),
    }
}

/// Formats a daily peak UV index along with a short risk category label.
#[must_use]
pub fn format_uv_index(uv_max: Option<f64>) -> String {
    match uv_max {
        Some(uv) => {
            let clean = uv.max(0.0);
            let level = if clean < 3.0 {
                "Low"
            } else if clean < 6.0 {
                "Mod"
            } else if clean < 8.0 {
                "High"
            } else if clean < 11.0 {
                "V.High"
            } else {
                "Extreme"
            };
            format!("{clean:.1} ({level})")
        }
        None => "--".to_string(),
    }
}

/// Formats latitude/longitude coordinates cleanly with hemisphere indicators.
#[must_use]
pub fn format_coordinates(latitude: f64, longitude: f64, ascii: bool) -> String {
    let lat_dir = if latitude >= 0.0 { 'N' } else { 'S' };
    let lon_dir = if longitude >= 0.0 { 'E' } else { 'W' };
    let deg = if ascii { "deg" } else { "°" };
    format!(
        "{:.2}{deg}{lat_dir}, {:.2}{deg}{lon_dir}",
        latitude.abs(),
        longitude.abs()
    )
}

/// Formats an ISO `YYYY-MM-DD` date string into `Tue, Dec 09` for forecast cards.
#[must_use]
pub fn format_forecast_date(iso_date: &str) -> String {
    match NaiveDate::parse_from_str(iso_date, "%Y-%m-%d") {
        Ok(date) => date.format("%a, %b %d").to_string(),
        Err(_) => iso_date.to_string(),
    }
}

/// Formats an ISO `YYYY-MM-DD` date string into a short weekday label (`Tue`).
#[must_use]
pub fn format_short_weekday(iso_date: &str) -> String {
    match NaiveDate::parse_from_str(iso_date, "%Y-%m-%d") {
        Ok(date) => date.format("%a").to_string(),
        Err(_) => iso_date.to_string(),
    }
}

/// Formats remaining seconds into `MM:SS` for the auto-refresh countdown.
#[must_use]
pub fn format_countdown(total_secs: u64) -> String {
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins:02}:{secs:02}")
}
