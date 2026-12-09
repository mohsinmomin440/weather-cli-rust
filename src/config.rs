//! Application configuration constants and runtime settings.

use std::time::Duration;

use clap::ValueEnum;

/// Display title shown in the terminal header and CLI help text.
pub const APP_NAME: &str = "Rust Weather CLI";

/// Short tagline shown in the dashboard header.
pub const APP_TAGLINE: &str = "Real-Time Weather at Your Fingertips";

/// Developer / creator credit displayed in the UI and documentation.
pub const DEVELOPER_NAME: &str = "Mohsinali Momin";

/// Primary branding badge displayed in the dashboard header.
pub const POWERED_BY_LABEL: &str = "Powered by Mohsinali Momin";

/// Attribution required by Open-Meteo's free API terms.
pub const API_ATTRIBUTION: &str = "Weather Data by Open-Meteo";

/// Open-Meteo website reference shown in the footer.
pub const API_WEBSITE: &str = "open-meteo.com";

/// HTTPS endpoint for Open-Meteo city geocoding.
pub const GEOCODING_API_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";

/// HTTPS endpoint for Open-Meteo weather forecasts.
pub const WEATHER_API_URL: &str = "https://api.open-meteo.com/v1/forecast";

/// Number of daily forecast days requested from Open-Meteo.
pub const FORECAST_DAYS: u8 = 5;

/// Total HTTP request timeout in seconds.
pub const REQUEST_TIMEOUT_SECS: u64 = 10;

/// TCP/TLS connection establishment timeout in seconds.
pub const CONNECT_TIMEOUT_SECS: u64 = 5;

/// Background auto-refresh interval in seconds (10 minutes).
pub const AUTO_REFRESH_SECS: u64 = 600;

/// Refresh interval in milliseconds for the clock and loading spinner.
pub const UI_TICK_MS: u64 = 120;

/// Maximum accepted city search string length (in characters).
pub const MAX_CITY_INPUT_LEN: usize = 80;

/// Display unit for temperatures across the dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum TemperatureUnit {
    #[default]
    Celsius,
    Fahrenheit,
}

impl TemperatureUnit {
    /// Returns the toggled opposite temperature unit.
    #[must_use]
    pub fn toggled(self) -> Self {
        match self {
            Self::Celsius => Self::Fahrenheit,
            Self::Fahrenheit => Self::Celsius,
        }
    }

    /// Short display label (`°C`/`°F` or ASCII `C`/`F`).
    #[must_use]
    pub fn label(self, ascii: bool) -> &'static str {
        match (self, ascii) {
            (Self::Celsius, false) => "°C",
            (Self::Celsius, true) => "C",
            (Self::Fahrenheit, false) => "°F",
            (Self::Fahrenheit, true) => "F",
        }
    }
}

/// Runtime configuration used to construct API clients and UI preferences.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub geocoding_url: String,
    pub weather_url: String,
    pub request_timeout: Duration,
    pub connect_timeout: Duration,
    pub auto_refresh_interval: Duration,
    pub forecast_days: u8,
    pub ascii_icons: bool,
    pub temperature_unit: TemperatureUnit,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            geocoding_url: GEOCODING_API_URL.to_string(),
            weather_url: WEATHER_API_URL.to_string(),
            request_timeout: Duration::from_secs(REQUEST_TIMEOUT_SECS),
            connect_timeout: Duration::from_secs(CONNECT_TIMEOUT_SECS),
            auto_refresh_interval: Duration::from_secs(AUTO_REFRESH_SECS),
            forecast_days: FORECAST_DAYS,
            ascii_icons: should_default_to_ascii(),
            temperature_unit: TemperatureUnit::Celsius,
        }
    }
}

impl AppConfig {
    /// Overrides whether ASCII fallback icons are used instead of Unicode symbols.
    #[must_use]
    pub fn with_ascii_icons(mut self, ascii: bool) -> Self {
        if ascii {
            self.ascii_icons = true;
        }
        self
    }

    /// Sets the initial display temperature unit.
    #[must_use]
    pub fn with_temperature_unit(mut self, unit: TemperatureUnit) -> Self {
        self.temperature_unit = unit;
        self
    }

    /// Overrides the API base URLs (primarily useful for tests with local mock servers).
    #[must_use]
    pub fn with_endpoints(
        mut self,
        geocoding_url: impl Into<String>,
        weather_url: impl Into<String>,
    ) -> Self {
        self.geocoding_url = geocoding_url.into();
        self.weather_url = weather_url.into();
        self
    }
}

/// Detects environments that explicitly ask for ASCII-only output.
///
/// Modern Windows 10/11 PowerShell and Windows Terminal support Unicode symbols,
/// so we enable Unicode by default unless an explicit compatibility signal is present.
#[must_use]
pub fn should_default_to_ascii() -> bool {
    if std::env::var_os("RUST_WEATHER_ASCII").is_some() {
        return true;
    }

    if let Ok(term) = std::env::var("TERM") {
        let lower = term.to_ascii_lowercase();
        if lower == "vt100" || lower == "linux" {
            return true;
        }
    }

    false
}
