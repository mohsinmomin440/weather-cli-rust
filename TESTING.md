# Testing & Verification Guide

> **Powered by Mohsinali Momin** | Offline Automated Test Architecture

All automated tests in [`tests/weather_tests.rs`](tests/weather_tests.rs) are **100% deterministic and offline**—they never require an active internet connection.

---

## 1. Running the Test & Quality Suite

Run these commands from `d:\BCA\SEM-6\weather-cli-rust` in PowerShell:

```powershell
# Run all automated tests
cargo test

# Verify code formatting
cargo fmt --check

# Fast compile check across all targets (bin, lib, tests)
cargo check --all-targets

# Run Rust linter with warnings treated as errors
cargo clippy --all-targets -- -D warnings

# Build optimized release binary
cargo build --release
```

---

## 2. How Offline Mock Testing Works

Instead of hitting live Open-Meteo servers during `cargo test`, the integration tests spin up temporary local HTTP servers using `tokio::net::TcpListener` bound to `127.0.0.1:0` (ephemeral OS-assigned port) and pass those local URLs via `AppConfig::default().with_endpoints(geo_url, weather_url)`:

- Tests the **real asynchronous `reqwest::Client` HTTP pipeline** (`query` serialization, status code validation, body reading, JSON parsing, and timeout enforcement).
- Simulates `200 OK`, empty geocoding results, malformed JSON, `500 Internal Server Error`, and artificial request delays longer than `request_timeout`.
- Runs in milliseconds with zero external test dependencies.

---

## 3. Summary of Automated Tests (`tests/weather_tests.rs`)

| Test Name | What It Verifies |
| :--- | :--- |
| `test_weather_code_conversion_and_icons` | Maps WMO codes (`0`, `2`, `45`, `63`, `73`, `95`, unknown `999`) to descriptions, categories, day/night Unicode icons, ASCII fallback labels, and 5-line weather art. |
| `test_temperature_and_metric_formatting` | Verifies Celsius formatting (`-0.02` -> `0.0°C`), ASCII temperature mode, Celsius-to-Fahrenheit math, wind/humidity/precipitation clamping, coordinates, and `NaiveDate` forecast formatting. |
| `test_city_input_validation` | Accepts `"Keshod"`, `"  New   York  "` (normalizing spaces), `"São Paulo"`, `"St. John's"`, `"Keshod, India"`; rejects empty strings, whitespace, digits-only, symbols, and `>80` chars. |
| `test_cli_argument_parsing` | Tests `CliArgs::try_parse_from` with no args, `--city Keshod`, `-c Ahmedabad --ascii`, and rejects invalid `--city` inputs. |
| `test_api_response_deserialization_and_missing_fields` | Parses Open-Meteo Geocoding & Forecast JSON, handles empty `results` and `null` optional daily values gracefully, rejects missing required fields (`temperature_2m`), and rejects malformed JSON. |
| `test_weather_service_mock_success` | Executes full `WeatherService::get_weather_for_city("Keshod")` against local mock HTTP servers and verifies `Location`, `CurrentWeather`, and all `5` forecast days. |
| `test_weather_service_error_handling_offline` | Verifies `CityNotFound`, `Parse` (broken JSON), `ApiStatus { status: 500 }`, and `Timeout` error variants over local mock HTTP connections. |
| `test_app_state_interactions_and_ui_render` | Exercises typing `"Qatar"` in `Editing` mode without quitting, `Enter` submission, `←`/`→` forecast card selection, `R` refresh action, `Q` quit, and full Ratatui `TestBackend` rendering at `110x32`, `70x22`, and `32x12`. |
