//! Location and Open-Meteo Geocoding API response models.

use serde::Deserialize;

/// Top-level JSON response returned by Open-Meteo's `/v1/search` endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct GeocodingResponse {
    /// Open-Meteo omits `results` when no city matches the search term.
    #[serde(default)]
    pub results: Option<Vec<GeocodingResult>>,
}

/// A single matching place from Open-Meteo's geocoding database.
#[derive(Debug, Clone, Deserialize)]
pub struct GeocodingResult {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub country_code: Option<String>,
    #[serde(default)]
    pub admin1: Option<String>,
    #[serde(default)]
    pub timezone: Option<String>,
    #[serde(default)]
    pub population: Option<u64>,
}

/// Clean domain representation of a resolved geographic location.
#[derive(Debug, Clone, PartialEq)]
pub struct Location {
    pub name: String,
    pub country: String,
    pub country_code: Option<String>,
    pub region: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
}

impl Location {
    /// Returns `"City, Country"` (or just `"City"` if country is unavailable).
    #[must_use]
    pub fn display_name(&self) -> String {
        if self.country.is_empty() || self.country == "Unknown" {
            self.name.clone()
        } else {
            format!("{}, {}", self.name, self.country)
        }
    }
}

impl From<GeocodingResult> for Location {
    fn from(raw: GeocodingResult) -> Self {
        Self {
            name: raw.name,
            country: raw.country.unwrap_or_else(|| "Unknown".to_string()),
            country_code: raw.country_code,
            region: raw.admin1.filter(|r| !r.trim().is_empty()),
            latitude: raw.latitude,
            longitude: raw.longitude,
            timezone: raw.timezone.unwrap_or_else(|| "auto".to_string()),
        }
    }
}
