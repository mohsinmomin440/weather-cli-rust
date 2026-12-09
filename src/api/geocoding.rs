//! Open-Meteo Geocoding API client (`/v1/search`).

use crate::api::execute_json_request;
use crate::error::{AppResult, WeatherError};
use crate::models::{GeocodingResponse, GeocodingResult, Location};
use crate::utils::formatting::validate_city_name;

/// Asynchronous client for resolving city names into geographic coordinates.
#[derive(Debug, Clone)]
pub struct GeocodingClient {
    http: reqwest::Client,
    base_url: String,
}

impl GeocodingClient {
    /// Creates a new `GeocodingClient` sharing an existing `reqwest::Client`.
    #[must_use]
    pub fn new(http: reqwest::Client, base_url: impl Into<String>) -> Self {
        Self {
            http,
            base_url: base_url.into(),
        }
    }

    /// Searches Open-Meteo Geocoding API for `raw_city` and returns the best match.
    ///
    /// Supports both plain names (e.g., `"Keshod"`) and `"City, Country"` hints
    /// (e.g., `"Keshod, India"`).
    pub async fn search_city(&self, raw_city: &str) -> AppResult<Location> {
        let normalized = validate_city_name(raw_city)?;
        let (search_term, region_hint) = split_city_and_hint(&normalized);

        let request = self.http.get(&self.base_url).query(&[
            ("name", search_term.as_str()),
            ("count", "8"),
            ("language", "en"),
            ("format", "json"),
        ]);

        let response: GeocodingResponse =
            execute_json_request(request, "Open-Meteo geocoding API").await?;

        let results = response
            .results
            .filter(|items| !items.is_empty())
            .ok_or_else(|| WeatherError::CityNotFound(normalized.clone()))?;

        let best = select_best_match(results, &search_term, region_hint.as_deref())
            .ok_or(WeatherError::CityNotFound(normalized))?;

        Ok(Location::from(best))
    }
}

/// Splits `"City, Hint"` into `("City", Some("Hint"))`, or returns `(input, None)`.
fn split_city_and_hint(input: &str) -> (String, Option<String>) {
    if let Some((city, hint)) = input.split_once(',') {
        let clean_city = city.trim();
        let clean_hint = hint.trim();
        if !clean_city.is_empty() && !clean_hint.is_empty() {
            return (clean_city.to_string(), Some(clean_hint.to_string()));
        }
    }
    (input.replace(',', " ").trim().to_string(), None)
}

/// Picks the most relevant geocoding candidate using optional country/region hint,
/// exact city name matching, and population ranking.
fn select_best_match(
    mut results: Vec<GeocodingResult>,
    query_city: &str,
    hint: Option<&str>,
) -> Option<GeocodingResult> {
    if let Some(hint_text) = hint {
        let hint_lower = hint_text.to_ascii_lowercase();
        let filtered: Vec<GeocodingResult> = results
            .iter()
            .filter(|item| {
                let country_match = item
                    .country
                    .as_deref()
                    .is_some_and(|c| c.to_ascii_lowercase().contains(&hint_lower));
                let code_match = item
                    .country_code
                    .as_deref()
                    .is_some_and(|c| c.eq_ignore_ascii_case(&hint_lower));
                let region_match = item
                    .admin1
                    .as_deref()
                    .is_some_and(|r| r.to_ascii_lowercase().contains(&hint_lower));
                country_match || code_match || region_match
            })
            .cloned()
            .collect();

        if !filtered.is_empty() {
            results = filtered;
        }
    }

    let query_lower = query_city.to_ascii_lowercase();
    results.sort_by(|a, b| {
        let a_exact = a.name.to_ascii_lowercase() == query_lower;
        let b_exact = b.name.to_ascii_lowercase() == query_lower;
        b_exact
            .cmp(&a_exact)
            .then_with(|| b.population.unwrap_or(0).cmp(&a.population.unwrap_or(0)))
    });

    results.into_iter().next()
}
