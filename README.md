<div align="center">

# ☀ Rust Weather CLI

**Real-Time Weather at Your Fingertips** — **Powered by Mohsinali Momin**

A fast, asynchronous, dark-navy & neon-cyan terminal weather dashboard built with **Rust**, **Ratatui**, **Crossterm**, **Tokio**, and **Reqwest**, using live keyless data from **Open-Meteo**.

[![Rust](https://img.shields.io/badge/Rust-Stable%202024-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![API: Open-Meteo](https://img.shields.io/badge/API-Open--Meteo-00E5FF)](https://open-meteo.com/)
[![Author: Mohsinali Momin](https://img.shields.io/badge/Powered%20by-Mohsinali%20Momin-38BDF8)](CREDITS.md)

</div>

---

## Dashboard Preview

```text
 ╭──────────────────────────────────────────────────────────────────────────────────────────────────────────╮
 │ ☀ RUST WEATHER CLI  │  Real-Time Weather at Your Fingertips                ⚡ Powered by Mohsinali Momin │
 │   Active: Keshod, India                                                       Wed, 09 Dec 2026  15:20:00 │
 ╰──────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 ╭ Search City [Press / to type] ───────────────────────────────────────────────────────────────────────────╮
 │ ▸ City: Keshod                                                                 [Enter] Search  [R] Sync  │
 │ ● Live weather loaded for Keshod, India (21.30, 70.25)                                                   │
 ╰──────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 ╭ Current Weather ─────────────────────────────────────────────────────────────────────────────────────────╮
 │╭────────────────────────────────────────╮╭──────────────────────────────────────────────────────────────╮│
 ││                  \   /                 ││ ◈ Keshod, India                                              ││
 ││                   .-.                  ││   Gujarat • 21.30°N, 70.25°E (IST)                          ││
 ││                ― (   ) ―               ││   Feels Like    : 30.1°C                                     ││
 ││                   `-'                  ││   Humidity      : 44%  [████░░░░░░]                          ││
 ││                  /   \                 ││   Wind Speed    : 14.2 km/h (NW)                             ││
 ││             29.4°C (84.9°F)            ││   Precipitation : 0.0 mm                                     ││
 ││               ☀ Clear Sky              ││   Sun & UV      : 07:10 - 17:58  •  UV 6.4 (High)            ││
 │╰────────────────────────────────────────╯╰──────────────────────────────────────────────────────────────╯│
 ╰──────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 ╭ 5-Day Forecast  •  Wed: Wind 14.4 km/h  •  UV 6.4 (High)  •  Sun 07:10-17:58 ─────────────────────────────╮
 │╭───────────────────╮╭───────────────────╮╭────────────────────╮╭───────────────────╮╭───────────────────╮│
 ││    Wed, Dec 09    ││    Thu, Dec 10    ││     Fri, Dec 11    ││    Sat, Dec 12    ││    Sun, Dec 13    ││
 ││         ☀         ││         ⛅        ││          ☁         ││         ☔        ││         ⚡        ││
 ││       Clear       ││     P. Cloudy     ││      Overcast      ││    Light Rain     ││      T-Storm      ││
 ││     ▲ 31.2°C      ││     ▲ 30.0°C      ││      ▲ 28.4°C      ││     ▲ 26.1°C      ││     ▲ 29.7°C      ││
 ││     ▼ 18.5°C      ││     ▼ 17.9°C      ││      ▼ 17.1°C      ││     ▼ 16.4°C      ││     ▼ 17.8°C      ││
 ││       ☂ 0%        ││       ☂ 15%       ││        ☂ 25%       ││       ☂ 80%       ││       ☂ 60%       ││
 ││     14.4 km/h     ││     16.0 km/h     ││      18.2 km/h     ││     22.5 km/h     ││     15.8 km/h     ││
 │╰───────────────────╯╰───────────────────╯╰────────────────────╯╰───────────────────╯╰───────────────────╯│
 ╰──────────────────────────────────────────────────────────────────────────────────────────────────────────╯
 ╭──────────────────────────────────────────────────────────────────────────────────────────────────────────╮
 │ [/] Search   [R] Refresh   [<-/->] Day   [U] C/F   [A] Icons   [Q/Esc] Exit                              │
 │ Mohsinali Momin • Open-Meteo API (open-meteo.com)      [NAV | °C | UNICODE • Sync 09:58]  Status: Online │
 ╰──────────────────────────────────────────────────────────────────────────────────────────────────────────╯
```

---

## Key Features

- **Dark-Navy & Neon-Cyan Ratatui UI**: Bordered cards, live clock, animated loading spinner, 5-line condition weather artwork, and humidity gauge bar.
- **Keyless Live Open-Meteo Data**: Worldwide city lookup via Geocoding API (`/v1/search` with `"City, Country"` hint matching) and Forecast API (`/v1/forecast`).
- **Complete Current & Daily Telemetry**: Temperature (`°C` & `°F`), feels-like, humidity, wind speed + 8-point compass direction (`NW`, `SE`, etc.), precipitation, sunrise/sunset times, UV index, and 5-day forecast cards.
- **Smooth Interactive Controls**:
  - Live **`°C` / `°F`** toggle (`U` key or `--unit fahrenheit`)
  - Session **Recent City History** (`↑` / `↓` while typing in Search)
  - **Horizontal Search Scrolling** for long city names on narrow terminals
  - **Auto-Edit Recovery** when a city typo returns `CityNotFound`
  - **10-Minute Background Auto-Refresh** with a live `Sync MM:SS` countdown
  - **Unicode & ASCII Fallback** (`A` key or `--ascii`) for Windows Terminal & legacy PowerShell consoles
- **Non-Blocking Async Engine**: Tokio (`tokio::select!`) keeps keyboard input instant while HTTPS requests run in the background, plus `TerminalGuard` + panic hook restore the terminal cleanly on exit or error.
- **100% Offline Test Suite**: Mock HTTP TCP servers and Ratatui `TestBackend` UI tests run deterministically with zero internet dependency.

---

## Documentation Suite

| Document | Description |
| :--- | :--- |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | System layers, Mermaid flowcharts, async concurrency model, and complete file-by-file *"what does what"* guide |
| [`API_INTEGRATION.md`](API_INTEGRATION.md) | Open-Meteo Geocoding & Forecast endpoints, JSON field mappings, WMO weather code table (`0`–`99`), and pure-Rust TLS |
| [`UI_GUIDE.md`](UI_GUIDE.md) | Dark-navy / neon-cyan RGB palette, responsive layout breakpoints, `[EDITING]` vs `[NAV]` shortcuts, and Windows tips |
| [`TESTING.md`](TESTING.md) | Offline mock TCP server test setup, Ratatui `TestBackend` rendering tests, and coverage summary |
| [`BEGINNER_GUIDE.md`](BEGINNER_GUIDE.md) | Plain-language explanation of Rust concepts (`let`, structs, enums, ownership, borrowing, `Result`, `async/await`) |
| [`CREDITS.md`](CREDITS.md) | Developer credits (**Mohsinali Momin**), Open-Meteo attribution, and Rust crate acknowledgments |
| [`CHANGELOG.md`](CHANGELOG.md) | Version history and release notes (`v1.0.0`) |
| [`LICENSE`](LICENSE) | MIT License (Copyright © 2026 Mohsinali Momin) |

---

## 1. What Is Rust?

**Rust** is a modern systems programming language focused on **speed**, **memory safety**, and **reliability**. Instead of a garbage collector or unsafe manual memory management, Rust verifies memory safety at compile time using its ownership and borrowing rules, compiling directly to a fast standalone native `.exe` on Windows.

---

## 2. What This Project Does

**Rust Weather CLI** turns your Windows PowerShell or Windows Terminal into a real-time weather telemetry dashboard:
1. Resolves any city name to coordinates using Open-Meteo's Geocoding API (no API key needed).
2. Fetches real-time conditions and a 5-day daily forecast (`timezone=auto`, `forecast_days=5`).
3. Renders responsive panels using Ratatui and Crossterm without ever freezing the terminal UI during network requests.

---

## 3. Required Software

1. **Rust Toolchain** (`rustc`, `cargo`, `rustup`)
2. **Windows Terminal** (recommended on Windows 10/11) or **PowerShell** (`powershell.exe` / PowerShell 7 `pwsh.exe`)
3. **Internet Connection** (at runtime for live Open-Meteo lookups; all automated tests run offline)
4. **C Linker Toolchain** (handled automatically via `stable-x86_64-pc-windows-gnu` in [`rust-toolchain.toml`](rust-toolchain.toml), or Visual Studio C++ Build Tools)

---

## 4. How to Install Rust on Windows

1. Download **`rustup-init.exe`** (64-bit) from https://www.rust-lang.org/tools/install and run it.
2. Install the self-contained Windows GNU toolchain (no 5 GB Visual Studio C++ download required):
   ```powershell
   rustup toolchain install stable-x86_64-pc-windows-gnu
   ```
   *(This project's [`rust-toolchain.toml`](rust-toolchain.toml) selects `stable-x86_64-pc-windows-gnu` automatically.)*
3. Restart PowerShell or Windows Terminal so `%USERPROFILE%\.cargo\bin` is active on your `PATH`.

---

## 5. How to Verify Rust Installation

```powershell
rustc --version
cargo --version
rustup --version
```

---

## 6. How to Create This Project from Scratch

```powershell
mkdir weather-cli-rust
cd weather-cli-rust
cargo init --name rust-weather-cli
```

Then split responsibilities into modular directories (`src/api/`, `src/models/`, `src/services/`, `src/ui/`, `src/utils/`), expose modules via `src/lib.rs`, and add integration tests in `tests/weather_tests.rs`.

---

## 7. How to Run the Project

```powershell
cd d:\BCA\SEM-6\weather-cli-rust
```

*(Optional for legacy Windows PowerShell 5.1 `conhost.exe` to enable UTF-8 icons:)*
```powershell
chcp 65001
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
```

Launch commands:
```powershell
# Interactive prompt mode
cargo run

# Fetch a city immediately
cargo run -- --city Keshod
cargo run -- --city Ahmedabad

# Build & run optimized release executable (fastest startup)
cargo build --release
.\target\release\rust-weather-cli.exe --city Keshod
```

---

## 8. How to Search for Weather

1. Launch with `cargo run` to start directly in **`[EDITING]`** mode inside the City Search box.
2. Type a city name (e.g. `Keshod`, `Ahmedabad`, `New York`, `Keshod, India`) and press **`Enter`**.
3. Use **`↑` / `↓`** while typing to recall recent searched cities.
4. Once weather loads, the app enters **`[NAV]`** mode:
   - **`/`** (or **`S`** / **`Tab`**): Focus City Search to look up a new city
   - **`R`** (or **`F5`**): Refresh weather immediately (resets the 10-minute auto-sync timer)
   - **`←`** / **`→`**: Browse the 5 forecast cards (updates wind, UV, and sun times in the title)
   - **`U`**: Toggle between Celsius (**`°C`**) and Fahrenheit (**`°F`**)
   - **`A`**: Toggle between Unicode icons and ASCII fallback
   - **`Q`** or **`Esc`** (or **`Ctrl+C`** anytime): Exit cleanly and restore the terminal

---

## 9. All Supported Commands

| Command | Description |
| :--- | :--- |
| `cargo run` | Launch interactive TUI and prompt for a city |
| `cargo run -- --city Keshod` | Fetch and display live weather for Keshod |
| `cargo run -- --city Ahmedabad` | Fetch and display live weather for Ahmedabad |
| `cargo run -- -c "New York"` | Short `-c` flag for multi-word city names |
| `cargo run -- --city Keshod --unit fahrenheit` | Launch directly in Fahrenheit (`°F`) |
| `cargo run -- --ascii` | Use ASCII-safe icons and plain borders |
| `cargo run -- --city Keshod --ascii` | Fetch Keshod with ASCII fallback rendering |
| `cargo run -- --help` | Display CLI usage, flags, and author info |
| `cargo run -- --version` | Display application version |
| `cargo fmt --check` | Check Rust code formatting |
| `cargo check --all-targets` | Fast compile check across all targets |
| `cargo test` | Run all 8 offline unit & mock HTTP integration tests |
| `cargo clippy --all-targets -- -D warnings` | Run Rust linter checks |
| `cargo build --release` | Build optimized standalone release binary |

---

## 10. Troubleshooting

- **`linker 'link.exe' not found`**: Ensure `stable-x86_64-pc-windows-gnu` is installed (`rustup toolchain install stable-x86_64-pc-windows-gnu`); [`rust-toolchain.toml`](rust-toolchain.toml) configures it automatically.
- **Unicode icons show as boxes (`□`)**: Use **Windows Terminal** with *Cascadia Mono*, or press **`A`** in the app / pass `--ascii`.
- **`No matching city found`**: Verify spelling or add a country hint like `"Keshod, India"`.
- **`Network error` / `Timeout`**: Ensure outbound HTTPS (`port 443`) to `api.open-meteo.com` and `geocoding-api.open-meteo.com` is allowed.

---

## 11. Project Folder Structure

```text
weather-cli-rust/
├── .gitattributes              # GitHub Linguist classification (*.rs -> Rust, docs -> documentation)
├── .gitignore                  # Excludes /target/ build artifacts and OS temp files
├── Cargo.toml                  # Crate metadata, dependencies, and release profile
├── Cargo.lock                  # Reproducible locked dependency versions
├── rust-toolchain.toml         # Pins stable-x86_64-pc-windows-gnu for self-contained linking
├── LICENSE                     # MIT License (Copyright © 2026 Mohsinali Momin)
├── README.md                   # Project overview, preview, commands, and troubleshooting
├── ARCHITECTURE.md             # System layers, data flow, and file-by-file reference
├── API_INTEGRATION.md          # Open-Meteo API endpoints, schemas, and WMO code mappings
├── UI_GUIDE.md                 # Dashboard palette, responsive panels, and keyboard controls
├── TESTING.md                  # Offline test architecture & test coverage guide
├── BEGINNER_GUIDE.md           # Beginner-friendly walkthrough of Rust concepts & files
├── CREDITS.md                  # Developer credits (Mohsinali Momin) & library attributions
├── CHANGELOG.md                # Release changelog
├── src/
│   ├── main.rs                 # Binary entry point, terminal setup/restore, Tokio event loop
│   ├── lib.rs                  # Library root exporting modules for main.rs and integration tests
│   ├── app.rs                  # Interactive UI state machine, history, unit toggle, auto-refresh
│   ├── cli.rs                  # Clap CLI parser (--city, --unit, --ascii, --help)
│   ├── config.rs               # Endpoints, branding, TemperatureUnit, timeouts, Unicode detection
│   ├── error.rs                # WeatherError enum and user-friendly error mapping
│   ├── api/
│   │   ├── mod.rs              # Shared Reqwest HTTP client (pure-Rust TLS) & JSON helper
│   │   ├── geocoding.rs        # Open-Meteo /v1/search geocoding client
│   │   └── weather.rs          # Open-Meteo /v1/forecast current & 5-day client
│   ├── models/
│   │   ├── mod.rs              # Re-exports model structs
│   │   ├── location.rs         # Geocoding DTOs & Location model
│   │   ├── current_weather.rs  # CurrentWeatherDto & validated CurrentWeather model
│   │   └── forecast.rs         # DailyForecastDto, DailyForecast, & WeatherReport
│   ├── services/
│   │   ├── mod.rs              # Service module exports
│   │   └── weather_service.rs  # WeatherService combining geocoding & forecast retrieval
│   ├── ui/
│   │   ├── mod.rs              # Dark-navy/neon-cyan Theme palette & top-level render()
│   │   ├── layout.rs           # Responsive Ratatui screen layout & card calculations
│   │   ├── header.rs           # App title, icon, clock, Powered by Mohsinali Momin badge
│   │   ├── search.rs           # Search bar, horizontal scroll, history hint, spinner
│   │   ├── current_weather.rs  # Welcome state, weather art hero, metrics, sun/UV & wind dir
│   │   ├── forecast.rs         # Five-day forecast cards with °C/°F, rain %, wind & UV title
│   │   └── footer.rs           # Keyboard shortcuts, developer/API credit, sync countdown
│   └── utils/
│       ├── mod.rs              # Utility module exports
│       ├── weather_codes.rs    # WMO code descriptions, icons, and 5-line hero artwork
│       └── formatting.rs       # Validation, unit conversion, wind compass, UV & date formatters
└── tests/
    └── weather_tests.rs        # Offline unit, mock HTTP server, and Ratatui TestBackend tests
```

---

## 12. Technologies Used

| Crate | Purpose |
| :--- | :--- |
| **`ratatui`** | Terminal UI layout, bordered panels, styled widgets, and rendering |
| **`crossterm`** | Cross-platform raw mode, alternate screen, and Windows/Unix key events |
| **`tokio`** | Asynchronous runtime, non-blocking tasks, channels, and auto-refresh ticks |
| **`reqwest` + `rustls`** | HTTPS client (`oxitls-rustcrypto-provider` pure-Rust TLS) with JSON and timeouts |
| **`serde` & `serde_json`** | Type-safe JSON deserialization of Open-Meteo responses |
| **`clap`** | Command-line flag parsing (`--city`, `--unit`, `--ascii`, `--help`, `--version`) |
| **`chrono`** | Live local clock display and forecast date formatting |

---

## 13. Developer Credit & Open-Meteo Attribution

- **Developer & Creator**: **Mohsinali Momin** (*Powered by Mohsinali Momin*) — See [`CREDITS.md`](CREDITS.md) and [`LICENSE`](LICENSE).
- **Weather & Geocoding Data**: Provided free of charge (no API key required) by **[Open-Meteo](https://open-meteo.com/)**:
  - Forecast API: `https://api.open-meteo.com/v1/forecast`
  - Geocoding API: `https://geocoding-api.open-meteo.com/v1/search`
  - Weather data © Open-Meteo.com (licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).
