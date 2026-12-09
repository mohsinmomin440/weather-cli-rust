# System Architecture — Rust Weather CLI

> **Powered by Mohsinali Momin** | Clean Modular Architecture & Component Reference

This document explains how **Rust Weather CLI** is structured internally, how data flows from user input to the terminal screen, and **what each module, file, and component does**.

---

## 1. High-Level Architecture Layers

The application follows a **layered separation of concerns**. No single file does everything; instead, each layer has one clear job:

```mermaid
flowchart TD
    User["User (PowerShell / Windows Terminal)"] --> CLI["CLI Layer (src/cli.rs)"]
    User --> InputThread["Keyboard Reader Thread (src/main.rs)"]
    CLI --> MainLoop["Async Coordinator (src/main.rs)"]
    InputThread --> MainLoop
    MainLoop --> AppState["Application State Machine (src/app.rs)"]
    AppState --> UiRender["Terminal UI Layer (src/ui/*)"]
    MainLoop --> Service["Weather Service (src/services/weather_service.rs)"]
    Service --> GeoApi["Geocoding Client (src/api/geocoding.rs)"]
    Service --> WeatherApi["Forecast Client (src/api/weather.rs)"]
    GeoApi --> Models["Domain Models & DTOs (src/models/*)"]
    WeatherApi --> Models
    Models --> Utils["Formatting & WMO Codes (src/utils/*)"]
    UiRender --> Utils
    UiRender --> Terminal["Crossterm / Ratatui Terminal"]
```

---

## 2. End-to-End Request Flow (Step by Step)

Here is what happens when you type `Keshod` and press `Enter` (or pass `--city Keshod`):

```mermaid
sequenceDiagram
    participant U as User
    participant A as App (src/app.rs)
    participant M as Main Loop (src/main.rs)
    participant S as WeatherService
    participant G as GeocodingClient
    participant W as WeatherClient
    participant UI as Ratatui UI (src/ui/*)

    U->>A: Type "Keshod" + Enter
    A->>A: validate_city_name("Keshod")
    A-->>M: AppAction::FetchCity("Keshod")
    M->>A: start_loading() -> request_id = 1
    M->>UI: Render animated spinner immediately
    M->>S: tokio::spawn(get_weather_for_city("Keshod"))
    S->>G: GET /v1/search?name=Keshod
    G-->>S: Location (lat 21.30, lon 70.25, India)
    S->>W: GET /v1/forecast?latitude=21.30&longitude=70.25
    W-->>S: CurrentWeather + 5 DailyForecast items
    S-->>M: FetchOutcome(request_id = 1, Ok(WeatherReport))
    M->>A: on_weather_loaded(1, report)
    M->>UI: Render Current Weather + 5 Forecast Cards
```

---

## 3. What Does What? (Complete File-by-File Breakdown)

### Core Entry & Orchestration (`src/`)

| File | Responsibility ("What It Does") | Key Symbols |
| :--- | :--- | :--- |
| [`src/main.rs`](src/main.rs) | Entry point. Parses CLI flags, builds `WeatherService`, sets up terminal raw mode & alternate screen safely (`TerminalGuard` + panic hook), spawns a dedicated keyboard thread, runs `tokio::select!` for non-blocking HTTP + UI ticks (`120ms`), and cleanly restores the terminal on exit. | `main`, `run`, `TerminalGuard`, `install_panic_hook`, `spawn_city_fetch`, `spawn_location_refresh` |
| [`src/lib.rs`](src/lib.rs) | Exposes internal modules (`api`, `app`, `cli`, `config`, `error`, `models`, `services`, `ui`, `utils`) publicly so both `main.rs` and `tests/weather_tests.rs` share the exact same crate code. | Module exports |
| [`src/cli.rs`](src/cli.rs) | Defines command-line options (`--city` / `-c`, `--ascii`, `--help`, `--version`) using Clap and validates `--city` immediately via `parse_city_arg`. | `CliArgs`, `parse_city_arg` |
| [`src/config.rs`](src/config.rs) | Holds constants (`APP_NAME`, `DEVELOPER_NAME`, `POWERED_BY_LABEL`, Open-Meteo HTTPS URLs, `FORECAST_DAYS = 5`, timeouts, tick interval) and terminal Unicode/ASCII capability detection. | `AppConfig`, `should_default_to_ascii` |
| [`src/error.rs`](src/error.rs) | Central error enum (`WeatherError`) and `AppResult<T>` alias. Converts raw `reqwest::Error` and `std::io::Error` failures into clean, user-friendly messages (`user_message()`) without leaking internal details. | `WeatherError`, `AppResult` |
| [`src/app.rs`](src/app.rs) | Pure UI state machine decoupled from terminal I/O. Manages `InputMode` (`Editing` vs `Normal`), UTF-8 safe cursor editing, loading spinner frame index, forecast card selection (`selected_day`), stale response filtering (`active_request_id`), and `AppAction` outputs. | `App`, `InputMode`, `AppStatus`, `AppAction` |

---

### API Clients (`src/api/`)

| File | Responsibility ("What It Does") | Key Symbols |
| :--- | :--- | :--- |
| [`src/api/mod.rs`](src/api/mod.rs) | Registers the pure-Rust `oxitls-rustcrypto-provider` for `rustls` once via `std::sync::Once`, builds a shared `reqwest::Client` with request/connect timeouts, and provides `execute_json_request` so HTTP status checking and JSON parsing are never duplicated. | `build_http_client`, `execute_json_request` |
| [`src/api/geocoding.rs`](src/api/geocoding.rs) | Validates city input, calls Open-Meteo `/v1/search`, supports `"City, Country"` hints (e.g., `"Keshod, India"`), ranks exact city & population matches, and returns `WeatherError::CityNotFound` when no match exists. | `GeocodingClient`, `search_city`, `select_best_match` |
| [`src/api/weather.rs`](src/api/weather.rs) | Calls Open-Meteo `/v1/forecast` with `timezone=auto`, `forecast_days=5`, and all required current + daily variables, returning validated domain models. | `WeatherClient`, `fetch_weather` |

---

### Data Models (`src/models/`)

| File | Responsibility ("What It Does") | Key Symbols |
| :--- | :--- | :--- |
| [`src/models/location.rs`](src/models/location.rs) | Separates raw Open-Meteo geocoding JSON (`GeocodingResponse`, `GeocodingResult`) from the clean app domain struct (`Location`). | `GeocodingResponse`, `GeocodingResult`, `Location` |
| [`src/models/current_weather.rs`](src/models/current_weather.rs) | Deserializes `current` JSON safely with `Option` fields and validates required metrics via `TryFrom<CurrentWeatherDto>` so missing/null optional fields never panic. | `CurrentWeatherDto`, `CurrentWeather` |
| [`src/models/forecast.rs`](src/models/forecast.rs) | Converts Open-Meteo's parallel `daily` JSON arrays (`time`, `weather_code`, `temperature_2m_max`, `temperature_2m_min`, `precipitation_probability_max`, `wind_speed_10m_max`) into `Vec<DailyForecast>` and wraps the complete snapshot in `WeatherReport`. | `WeatherApiResponse`, `DailyForecastDto`, `DailyForecast`, `WeatherReport` |

---

### Service Layer (`src/services/`)

| File | Responsibility ("What It Does") | Key Symbols |
| :--- | :--- | :--- |
| [`src/services/weather_service.rs`](src/services/weather_service.rs) | Coordinates `GeocodingClient` and `WeatherClient` over a single shared `reqwest::Client`. Provides `get_weather_for_city` (geocoding + forecast) and `refresh_weather` (re-uses saved `Location` coordinates to avoid redundant geocoding calls). | `WeatherService` |

---

### Terminal UI Layer (`src/ui/`)

| File | Responsibility ("What It Does") | Key Symbols |
| :--- | :--- | :--- |
| [`src/ui/mod.rs`](src/ui/mod.rs) | Defines the dark-navy & neon-cyan `Theme` RGB palette, rounded/plain `panel_block` builder, loading `spinner_glyph`, weather color mapping, and top-level `render()`. | `Theme`, `panel_block`, `spinner_glyph`, `category_color`, `render` |
| [`src/ui/layout.rs`](src/ui/layout.rs) | Calculates responsive screen `Rect` slices for Header, Search, Current Weather, 5-Day Forecast, Footer, and narrow/small terminal fallbacks (`< 48x22`). | `DashboardLayout`, `compute_layout`, `compute_current_weather_columns`, `compute_forecast_cards` |
| [`src/ui/header.rs`](src/ui/header.rs) | Renders app title, live condition icon, tagline, active city, `Powered by Mohsinali Momin` badge, and live ticking clock. | `render` |
| [`src/ui/search.rs`](src/ui/search.rs) | Renders city input box, `[EDITING]` / `[Press / to type]` border highlight, terminal cursor placement, animated spinner, and validation/error/ready banner. | `render` |
| [`src/ui/current_weather.rs`](src/ui/current_weather.rs) | Renders welcome onboarding card (before first search) or 2-column weather hero (5-line weather art + °C/°F + condition) and details card (city, coordinates, feels-like, humidity gauge bar, wind speed, precipitation, condition, update time). | `render` |
| [`src/ui/forecast.rs`](src/ui/forecast.rs) | Renders 5 daily forecast cards (with cyan active card highlight controlled by `←`/`→` and selected-day peak wind in the title) or compact rows on narrow windows. | `render` |
| [`src/ui/footer.rs`](src/ui/footer.rs) | Renders mode-aware keyboard shortcuts, `Mohsinali Momin • Open-Meteo API` attribution, and live status badge. | `render` |

---

### Utilities & Tests (`src/utils/`, `tests/`)

| File | Responsibility ("What It Does") | Key Symbols |
| :--- | :--- | :--- |
| [`src/utils/weather_codes.rs`](src/utils/weather_codes.rs) | Maps WMO weather codes (`0`–`99`) to descriptions, short labels, `WeatherCategory`, Unicode/ASCII icons, and 5-line weather artwork. | `WeatherCategory`, `WeatherInfo`, `interpret_weather_code`, `weather_icon`, `weather_art` |
| [`src/utils/formatting.rs`](src/utils/formatting.rs) | Normalizes and validates city names (`validate_city_name`) and formats temperatures, Fahrenheit conversion, wind speeds, humidity, precipitation, coordinates, and calendar dates. | `validate_city_name`, `format_temperature`, `format_coordinates`, `format_forecast_date` |
| [`tests/weather_tests.rs`](tests/weather_tests.rs) | Runs 8 offline tests covering WMO codes, formatting, validation, CLI flags, JSON deserialization, local TCP mock HTTP error/success cases, app state transitions, and Ratatui rendering. | 8 automated test functions |

---

## 4. Key Architectural Decisions

1. **Zero UI Freezing (`tokio::select!` + OS Input Thread)**:
   Crossterm event polling runs in a lightweight background OS thread and sends keystrokes over an unbounded channel (`mpsc::unbounded_channel`). Network calls run via `tokio::spawn`. The main loop awaits both channels plus a `120ms` tick interval concurrently.
2. **Stale Request Protection (`active_request_id`)**:
   If a user searches `"London"`, then immediately searches `"Keshod"` before `"London"` finishes, `App` increments `active_request_id` and ignores any older response whose `request_id` does not match.
3. **Guaranteed Terminal Cleanup**:
   `TerminalGuard` implements `Drop` to disable raw mode, leave the alternate screen, and show the cursor on normal return *or* error. A custom panic hook performs the same cleanup if an unexpected panic ever occurs.
4. **Two Input Modes (`Editing` vs `Normal`)**:
   Separating typing mode from dashboard navigation ensures typing cities containing `'q'` or `'r'` (like `"Qatar"` or `"Rajkot"`) never triggers quit (`Q`) or refresh (`R`) mid-word.
5. **Pure-Rust TLS + Self-Contained Windows Build**:
   Using `reqwest` with `rustls-tls-webpki-roots-no-provider` and `oxitls-rustcrypto-provider` eliminates C/C++ compiler dependencies during builds while keeping HTTPS verification active.
