//! HTTP client construction and shared JSON request execution for Open-Meteo APIs.

pub mod geocoding;
pub mod weather;

use std::sync::Once;
use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::error::{AppResult, WeatherError};

static INIT_TLS_PROVIDER: Once = Once::new();

/// Ensures a pure-Rust TLS `CryptoProvider` is registered for `rustls` before
/// constructing any `reqwest` client (works without external C compilers).
fn ensure_tls_provider() {
    INIT_TLS_PROVIDER.call_once(|| {
        let _ = oxitls_rustcrypto_provider::provider().install_default();
    });
}

/// Builds a reusable asynchronous `reqwest::Client` with strict timeouts.
pub fn build_http_client(
    request_timeout: Duration,
    connect_timeout: Duration,
) -> AppResult<reqwest::Client> {
    ensure_tls_provider();
    reqwest::Client::builder()
        .timeout(request_timeout)
        .connect_timeout(connect_timeout)
        .user_agent(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ))
        .build()
        .map_err(|_| {
            WeatherError::Network("failed to initialize HTTPS client configuration".to_string())
        })
}

/// Executes an HTTP request, validates the status code, and deserializes JSON safely.
///
/// Both `GeocodingClient` and `WeatherClient` share this helper so HTTP error
/// handling, timeouts, and malformed JSON reporting stay completely consistent.
pub async fn execute_json_request<T: DeserializeOwned>(
    request: reqwest::RequestBuilder,
    context: &str,
) -> AppResult<T> {
    let response = request.send().await?;
    let status = response.status();

    if !status.is_success() {
        return Err(WeatherError::ApiStatus {
            status: status.as_u16(),
            context: context.to_string(),
        });
    }

    let body = response.text().await?;
    serde_json::from_str::<T>(&body)
        .map_err(|_| WeatherError::Parse(format!("malformed JSON from {context}")))
}
