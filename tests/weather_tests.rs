//! Comprehensive unit and offline integration tests for Rust Weather CLI.
//!
//! All API and service tests use local mock payloads / local TCP servers so
//! the test suite runs deterministically with zero internet dependency.

use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use rust_weather_cli::app::{App, AppAction, AppStatus, InputMode};
use rust_weather_cli::cli::CliArgs;
use rust_weather_cli::config::{AppConfig, TemperatureUnit};
use rust_weather_cli::error::WeatherError;
use rust_weather_cli::models::{GeocodingResponse, WeatherApiResponse};
use rust_weather_cli::services::WeatherService;
use rust_weather_cli::ui;
use rust_weather_cli::ui::search::visible_search_window;
use rust_weather_cli::utils::formatting::{
    celsius_to_fahrenheit, format_coordinates, format_countdown, format_forecast_date,
    format_humidity, format_precipitation, format_rain_probability, format_sun_time,
    format_temperature, format_temperature_mode, format_temperature_with_unit, format_uv_index,
    format_wind_speed, format_wind_with_direction, validate_city_name, wind_compass_direction,
};
use rust_weather_cli::utils::weather_codes::{
    WeatherCategory, interpret_weather_code, weather_art, weather_icon,
};

fn sample_geocoding_json() -> &'static str {
    r#"{
        "results": [
            {
                "id": 1267113,
                "name": "Keshod",
                "latitude": 21.3005,
                "longitude": 70.2495,
                "country": "India",
                "country_code": "IN",
                "admin1": "Gujarat",
                "timezone": "Asia/Kolkata",
                "population": 76193
            }
        ],
        "generationtime_ms": 0.41
    }"#
}

fn sample_weather_json() -> &'static str {
    r#"{
        "latitude": 21.25,
        "longitude": 70.25,
        "timezone": "Asia/Kolkata",
        "timezone_abbreviation": "IST",
        "current": {
            "time": "2026-12-09T14:00",
            "temperature_2m": 29.4,
            "relative_humidity_2m": 44,
            "apparent_temperature": 30.1,
            "precipitation": 0.0,
            "weather_code": 0,
            "wind_speed_10m": 14.2,
            "wind_direction_10m": 315.0,
            "is_day": 1
        },
        "daily": {
            "time": [
                "2026-12-09",
                "2026-12-10",
                "2026-12-11",
                "2026-12-12",
                "2026-12-13"
            ],
            "weather_code": [0, 2, 3, 61, 95],
            "temperature_2m_max": [31.2, 30.0, 28.4, 26.1, 29.7],
            "temperature_2m_min": [18.5, 17.9, 17.1, 16.4, 17.8],
            "precipitation_probability_max": [0, 15, 25, 80, 60],
            "wind_speed_10m_max": [14.4, 16.0, 18.2, 22.5, 15.8],
            "sunrise": [
                "2026-12-09T07:10",
                "2026-12-10T07:11",
                "2026-12-11T07:11",
                "2026-12-12T07:12",
                "2026-12-13T07:12"
            ],
            "sunset": [
                "2026-12-09T17:58",
                "2026-12-10T17:58",
                "2026-12-11T17:59",
                "2026-12-12T17:59",
                "2026-12-13T18:00"
            ],
            "uv_index_max": [6.4, 6.1, 5.2, 3.8, 6.5]
        }
    }"#
}

async fn spawn_mock_http_server(
    status_line: &'static str,
    body: &'static str,
    delay: Duration,
) -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind local test server");
    let addr = listener.local_addr().expect("local addr");

    tokio::spawn(async move {
        if let Ok((mut socket, _)) = listener.accept().await {
            let mut buf = [0u8; 2048];
            let _ = socket.read(&mut buf).await;
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            let response = format!(
                "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
            let _ = socket.shutdown().await;
        }
    });

    format!("http://{addr}")
}

#[test]
fn test_weather_code_conversion_and_icons() {
    let clear = interpret_weather_code(0);
    assert_eq!(clear.description, "Clear Sky");
    assert_eq!(clear.category, WeatherCategory::Clear);
    assert_eq!(weather_icon(clear.category, true, false), "☀");
    assert_eq!(weather_icon(clear.category, false, false), "☾");
    assert_eq!(weather_icon(clear.category, true, true), "[SUN]");

    let partly = interpret_weather_code(2);
    assert_eq!(partly.description, "Partly Cloudy");
    assert_eq!(partly.category, WeatherCategory::PartlyCloudy);

    let rain = interpret_weather_code(63);
    assert_eq!(rain.description, "Moderate Rain");
    assert_eq!(rain.category, WeatherCategory::Rain);
    assert_eq!(weather_icon(rain.category, true, true), "[RAIN]");

    let storm = interpret_weather_code(95);
    assert_eq!(storm.description, "Thunderstorm");
    assert_eq!(storm.category, WeatherCategory::Thunderstorm);

    let snow = interpret_weather_code(73);
    assert_eq!(snow.category, WeatherCategory::Snow);

    let fog = interpret_weather_code(45);
    assert_eq!(fog.category, WeatherCategory::Fog);

    let unknown = interpret_weather_code(999);
    assert_eq!(unknown.description, "Unknown Condition");
    assert_eq!(unknown.category, WeatherCategory::Unknown);
    assert_eq!(weather_art(unknown.category, true, true).len(), 5);
}

#[test]
fn test_temperature_and_metric_formatting() {
    assert_eq!(format_temperature(29.44), "29.4°C");
    assert_eq!(format_temperature(-0.02), "0.0°C");
    assert_eq!(format_temperature_mode(21.5, false), "21.5°C");
    assert_eq!(format_temperature_mode(21.5, true), "21.5 C");
    assert!((celsius_to_fahrenheit(0.0) - 32.0).abs() < 0.01);
    assert!((celsius_to_fahrenheit(100.0) - 212.0).abs() < 0.01);

    assert_eq!(format_wind_speed(14.26), "14.3 km/h");
    assert_eq!(format_wind_speed(-5.0), "0.0 km/h");
    assert_eq!(format_humidity(48), "48%");
    assert_eq!(format_humidity(140), "100%");
    assert_eq!(format_precipitation(1.25), "1.2 mm");
    assert_eq!(format_rain_probability(75), "75%");
    assert_eq!(
        format_coordinates(21.3005, 70.2495, false),
        "21.30°N, 70.25°E"
    );
    assert_eq!(
        format_coordinates(-33.8688, -70.6693, true),
        "33.87degS, 70.67degW"
    );
    assert_eq!(format_forecast_date("2026-12-09"), "Wed, Dec 09");
    assert_eq!(format_forecast_date("invalid-date"), "invalid-date");

    assert_eq!(
        format_temperature_with_unit(25.0, TemperatureUnit::Fahrenheit, false),
        "77.0°F"
    );
    assert_eq!(
        format_temperature_with_unit(25.0, TemperatureUnit::Fahrenheit, true),
        "77.0 F"
    );
    assert_eq!(wind_compass_direction(0.0), "N");
    assert_eq!(wind_compass_direction(315.0), "NW");
    assert_eq!(
        format_wind_with_direction(14.2, Some(315.0)),
        "14.2 km/h (NW)"
    );
    assert_eq!(format_wind_with_direction(14.2, None), "14.2 km/h");
    assert_eq!(format_sun_time(Some("2026-12-09T07:10")), "07:10");
    assert_eq!(format_sun_time(None), "--:--");
    assert_eq!(format_uv_index(Some(6.4)), "6.4 (High)");
    assert_eq!(format_uv_index(None), "--");
    assert_eq!(format_countdown(599), "09:59");
}

#[test]
fn test_city_input_validation() {
    assert_eq!(validate_city_name("Keshod").unwrap(), "Keshod");
    assert_eq!(validate_city_name("  New   York  ").unwrap(), "New York");
    assert_eq!(validate_city_name("São Paulo").unwrap(), "São Paulo");
    assert_eq!(validate_city_name("St. John's").unwrap(), "St. John's");
    assert_eq!(
        validate_city_name("Keshod, India").unwrap(),
        "Keshod, India"
    );

    assert!(matches!(
        validate_city_name(""),
        Err(WeatherError::Validation(_))
    ));
    assert!(matches!(
        validate_city_name("    "),
        Err(WeatherError::Validation(_))
    ));
    assert!(matches!(
        validate_city_name("12345"),
        Err(WeatherError::Validation(_))
    ));
    assert!(matches!(
        validate_city_name("@@@"),
        Err(WeatherError::Validation(_))
    ));
    assert!(matches!(
        validate_city_name(&"a".repeat(81)),
        Err(WeatherError::Validation(_))
    ));
}

#[test]
fn test_cli_argument_parsing() {
    let default_args = CliArgs::try_parse_from(["rust-weather-cli"]).unwrap();
    assert_eq!(default_args.city, None);
    assert_eq!(default_args.unit, TemperatureUnit::Celsius);
    assert!(!default_args.ascii);

    let keshod_args = CliArgs::try_parse_from(["rust-weather-cli", "--city", "Keshod"]).unwrap();
    assert_eq!(keshod_args.city.as_deref(), Some("Keshod"));

    let short_args = CliArgs::try_parse_from([
        "rust-weather-cli",
        "-c",
        "Ahmedabad",
        "--unit",
        "fahrenheit",
        "--ascii",
    ])
    .unwrap();
    assert_eq!(short_args.city.as_deref(), Some("Ahmedabad"));
    assert_eq!(short_args.unit, TemperatureUnit::Fahrenheit);
    assert!(short_args.ascii);

    let invalid_empty = CliArgs::try_parse_from(["rust-weather-cli", "--city", "   "]);
    assert!(invalid_empty.is_err());

    let invalid_symbols = CliArgs::try_parse_from(["rust-weather-cli", "--city", "###"]);
    assert!(invalid_symbols.is_err());
}

#[test]
fn test_api_response_deserialization_and_missing_fields() {
    let geo: GeocodingResponse = serde_json::from_str(sample_geocoding_json()).unwrap();
    let results = geo.results.unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].name, "Keshod");

    let empty_geo: GeocodingResponse =
        serde_json::from_str(r#"{"generationtime_ms": 0.2}"#).unwrap();
    assert!(empty_geo.results.is_none());

    let weather_resp: WeatherApiResponse = serde_json::from_str(sample_weather_json()).unwrap();
    let (tz, current, forecast) = weather_resp.into_weather_parts(5).unwrap();
    assert_eq!(tz, "IST");
    assert_eq!(current.temperature_c, 29.4);
    assert_eq!(current.humidity_percent, 44);
    assert!(current.is_day);
    assert_eq!(forecast.len(), 5);
    assert_eq!(forecast[3].precipitation_probability, 80);
    assert_eq!(forecast[4].wind_speed_max_kmh, 15.8);

    // Partial/null optional fields in daily arrays should be handled gracefully.
    let partial_json = r#"{
        "current": {
            "temperature_2m": 25.0,
            "weather_code": 1
        },
        "daily": {
            "time": ["2026-12-09"],
            "weather_code": [null],
            "temperature_2m_max": [27.0],
            "temperature_2m_min": [null],
            "precipitation_probability_max": [null],
            "wind_speed_10m_max": [null]
        }
    }"#;
    let partial_resp: WeatherApiResponse = serde_json::from_str(partial_json).unwrap();
    let (_, partial_cur, partial_days) = partial_resp.into_weather_parts(5).unwrap();
    assert_eq!(partial_cur.apparent_temperature_c, 25.0);
    assert_eq!(partial_cur.precipitation_mm, 0.0);
    assert_eq!(partial_days[0].temp_min_c, 27.0);
    assert_eq!(partial_days[0].precipitation_probability, 0);

    // Missing required core field must return Parse error instead of panicking.
    let missing_temp_json = r#"{"current": {"weather_code": 0}, "daily": {"time": ["2026-12-09"], "temperature_2m_max": [20.0]}}"#;
    let missing_resp: WeatherApiResponse = serde_json::from_str(missing_temp_json).unwrap();
    assert!(matches!(
        missing_resp.into_weather_parts(5),
        Err(WeatherError::Parse(_))
    ));

    // Malformed JSON check.
    let bad_json = serde_json::from_str::<WeatherApiResponse>("{not valid json");
    assert!(bad_json.is_err());
}

#[tokio::test]
async fn test_weather_service_mock_success() {
    let geo_url = spawn_mock_http_server("200 OK", sample_geocoding_json(), Duration::ZERO).await;
    let weather_url = spawn_mock_http_server("200 OK", sample_weather_json(), Duration::ZERO).await;

    let config = AppConfig::default().with_endpoints(geo_url, weather_url);
    let service = WeatherService::new(&config).unwrap();

    let report = service.get_weather_for_city("Keshod").await.unwrap();
    assert_eq!(report.location.name, "Keshod");
    assert_eq!(report.location.country, "India");
    assert_eq!(report.current.temperature_c, 29.4);
    assert_eq!(report.forecast.len(), 5);
}

#[tokio::test]
async fn test_weather_service_error_handling_offline() {
    // 1. City not found (empty results from Geocoding API).
    let geo_empty_url =
        spawn_mock_http_server("200 OK", r#"{"results": []}"#, Duration::ZERO).await;
    let dummy_weather_url = "http://127.0.0.1:9".to_string();
    let cfg_not_found = AppConfig::default().with_endpoints(geo_empty_url, dummy_weather_url);
    let svc_not_found = WeatherService::new(&cfg_not_found).unwrap();
    let err = svc_not_found
        .get_weather_for_city("AtlantisCity")
        .await
        .unwrap_err();
    assert!(matches!(err, WeatherError::CityNotFound(_)));

    // 2. Malformed JSON from Geocoding API.
    let geo_bad_json = spawn_mock_http_server("200 OK", "{broken-json", Duration::ZERO).await;
    let cfg_bad_json =
        AppConfig::default().with_endpoints(geo_bad_json, "http://127.0.0.1:9".to_string());
    let svc_bad_json = WeatherService::new(&cfg_bad_json).unwrap();
    let err = svc_bad_json
        .get_weather_for_city("Keshod")
        .await
        .unwrap_err();
    assert!(matches!(err, WeatherError::Parse(_)));

    // 3. HTTP 500 error from Weather API.
    let geo_ok = spawn_mock_http_server("200 OK", sample_geocoding_json(), Duration::ZERO).await;
    let weather_500 =
        spawn_mock_http_server("500 Internal Server Error", "{}", Duration::ZERO).await;
    let cfg_500 = AppConfig::default().with_endpoints(geo_ok, weather_500);
    let svc_500 = WeatherService::new(&cfg_500).unwrap();
    let err = svc_500.get_weather_for_city("Keshod").await.unwrap_err();
    assert!(matches!(err, WeatherError::ApiStatus { status: 500, .. }));

    // 4. Request timeout handling.
    let slow_geo = spawn_mock_http_server(
        "200 OK",
        sample_geocoding_json(),
        Duration::from_millis(400),
    )
    .await;
    let mut cfg_timeout =
        AppConfig::default().with_endpoints(slow_geo, "http://127.0.0.1:9".to_string());
    cfg_timeout.request_timeout = Duration::from_millis(80);
    let svc_timeout = WeatherService::new(&cfg_timeout).unwrap();
    let err = svc_timeout
        .get_weather_for_city("Keshod")
        .await
        .unwrap_err();
    assert_eq!(err, WeatherError::Timeout);
}

#[tokio::test]
async fn test_app_state_interactions_and_ui_render() {
    let mut app = App::new(None, false);
    assert_eq!(app.input_mode, InputMode::Editing);

    // Typing 'Q', 'a', 't', 'a', 'r' in Editing mode must NOT quit.
    for ch in "Qatar".chars() {
        let action = app.handle_key_event(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE));
        assert_eq!(action, AppAction::None);
        assert!(!app.should_quit);
    }
    assert_eq!(app.search_input, "Qatar");

    // Pressing Enter submits search and switches to Normal mode.
    let submit = app.handle_key_event(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(submit, AppAction::FetchCity("Qatar".to_string()));
    assert_eq!(app.input_mode, InputMode::Normal);

    // Load mock report via local mock service.
    let geo_url = spawn_mock_http_server("200 OK", sample_geocoding_json(), Duration::ZERO).await;
    let weather_url = spawn_mock_http_server("200 OK", sample_weather_json(), Duration::ZERO).await;
    let config = AppConfig::default().with_endpoints(geo_url, weather_url);
    let service = WeatherService::new(&config).unwrap();
    let report = service.get_weather_for_city("Keshod").await.unwrap();

    let req_id = app.start_loading("Fetching...");
    app.on_weather_loaded(req_id, report);
    assert!(!app.is_loading);
    assert!(matches!(app.status, AppStatus::Ready(_)));

    // Arrow keys browse the 5 forecast cards.
    app.handle_key_event(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
    assert_eq!(app.selected_day, 1);
    app.handle_key_event(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    assert_eq!(app.selected_day, 0);

    // 'R' in Normal mode triggers RefreshLocation.
    let refresh = app.handle_key_event(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE));
    assert!(matches!(refresh, AppAction::RefreshLocation(_)));

    // 'U' toggles Celsius <-> Fahrenheit across dashboard rendering.
    app.handle_key_event(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE));
    assert_eq!(app.temperature_unit, TemperatureUnit::Fahrenheit);

    // Render dashboard onto Ratatui TestBackend across responsive sizes.
    for (w, h) in [(110, 32), (70, 22), (32, 12)] {
        let backend = TestBackend::new(w, h);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| ui::render(frame, &app)).unwrap();

        if w == 110 {
            let rendered: String = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect();
            assert!(rendered.contains("Powered by Mohsinali Momin"));
            assert!(rendered.contains("Keshod, India"));
            assert!(rendered.contains("Open-Meteo"));
            assert!(rendered.contains("84.9°F"));
            assert!(rendered.contains("NW"));
        }
    }

    // Error recovery keeps Editing mode open on CityNotFound so user can fix typos.
    let err_req = app.start_loading("Searching...");
    app.on_weather_error(err_req, &WeatherError::CityNotFound("Keshoood".to_string()));
    assert_eq!(app.input_mode, InputMode::Editing);

    // Up/Down history recalls Keshod and restores unsent draft.
    app.search_input = "Draft".to_string();
    app.cursor_position = 5;
    app.handle_key_event(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
    assert_eq!(app.search_input, "Keshod");
    app.handle_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(app.search_input, "Draft");

    // Horizontal search window keeps long queries visible on narrow terminals.
    let (win, rel) = visible_search_window("Thiruvananthapuram", 18, 12);
    assert_eq!(win.chars().count(), 11);
    assert_eq!(rel, 11);

    // Auto-refresh fires once target timestamp has passed.
    app.next_refresh_at = Some(Instant::now() - Duration::from_secs(1));
    assert!(matches!(
        app.check_auto_refresh(),
        AppAction::RefreshLocation(_)
    ));

    // 'Q' in Normal mode exits cleanly.
    app.input_mode = InputMode::Normal;
    app.handle_key_event(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));
    assert!(app.should_quit);
}
