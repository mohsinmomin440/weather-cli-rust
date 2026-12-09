//! Centralized error types and user-friendly error conversion.

use std::fmt;

/// Convenient Result alias used throughout the application.
pub type AppResult<T> = Result<T, WeatherError>;

/// Errors that can occur across CLI parsing, input validation, HTTP requests,
/// JSON parsing, and terminal UI operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeatherError {
    /// User input (such as an empty or malformed city name) failed validation.
    Validation(String),
    /// The geocoding API returned zero matching locations for the requested city.
    CityNotFound(String),
    /// The HTTP request timed out before receiving a complete response.
    Timeout,
    /// Network connectivity, DNS, or TLS error occurred while contacting the API.
    Network(String),
    /// The remote API returned a non-success HTTP status code.
    ApiStatus { status: u16, context: String },
    /// Response JSON could not be parsed or was missing required weather fields.
    Parse(String),
    /// Terminal setup, drawing, or teardown failed.
    Terminal(String),
}

impl WeatherError {
    /// Returns a concise, safe message suitable for showing inside the terminal UI.
    #[must_use]
    pub fn user_message(&self) -> String {
        match self {
            Self::Validation(msg) => msg.clone(),
            Self::CityNotFound(city) => {
                format!("No matching city found for \"{city}\". Check spelling and try again.")
            }
            Self::Timeout => {
                "Weather request timed out. Check your internet connection and press R to retry."
                    .to_string()
            }
            Self::Network(detail) => format!("Network error: {detail}"),
            Self::ApiStatus { status, context } => {
                format!("Weather service returned HTTP {status} ({context}).")
            }
            Self::Parse(detail) => format!("Unexpected weather data format: {detail}"),
            Self::Terminal(detail) => format!("Terminal error: {detail}"),
        }
    }
}

impl fmt::Display for WeatherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.user_message())
    }
}

impl std::error::Error for WeatherError {}

impl From<std::io::Error> for WeatherError {
    fn from(err: std::io::Error) -> Self {
        Self::Terminal(err.to_string())
    }
}

impl From<reqwest::Error> for WeatherError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            return Self::Timeout;
        }
        if let Some(status) = err.status() {
            return Self::ApiStatus {
                status: status.as_u16(),
                context: "request failed".to_string(),
            };
        }
        if err.is_decode() {
            return Self::Parse("unable to read JSON response from Open-Meteo".to_string());
        }
        if err.is_connect() {
            return Self::Network(
                "unable to reach Open-Meteo. Please verify your internet connection.".to_string(),
            );
        }
        Self::Network("failed to complete HTTP request.".to_string())
    }
}
