# Changelog

All notable changes to **Rust Weather CLI** (Powered by Mohsinali Momin) are documented in this file.

## [1.0.0] — 2026-12-09

### Added
- **Interactive Ratatui Dashboard**: Dark-navy and neon-cyan terminal UI with rounded panels (`Header`, `City Search`, `Current Weather`, `5-Day Forecast`, and `Footer`).
- **Live Open-Meteo API Integration**:
  - Keyless city lookup via `https://geocoding-api.open-meteo.com/v1/search` (including `"City, Country"` hint matching).
  - Real-time conditions and 5-day forecast via `https://api.open-meteo.com/v1/forecast` (`timezone=auto`, `forecast_days=5`).
  - Complete WMO weather code (`0`–`99`) conversion with Unicode icons, 5-line weather artwork, and `--ascii` / `[A]` ASCII fallback mode.
- **Non-Blocking Async Architecture**: Tokio event loop combining keyboard events, HTTP requests, and 120ms UI ticks without freezing the screen.
- **CLI Support**: `--city` / `-c`, `--unit` / `-u` (`celsius` / `fahrenheit`), `--ascii`, `--help`, `--version`, and upfront city validation via Clap.
- **Enhanced UX & Live Telemetry**:
  - Live `°C`/`°F` unit toggle (`U` key), recent city search history (`↑`/`↓` in Search mode), horizontal search scrolling for narrow terminals, and automatic return to `[EDITING]` on `CityNotFound` typos.
  - Extra live Open-Meteo fields: compass wind direction (`N`/`NE`/`NW`), daily sunrise/sunset times, and UV index category.
  - Background 10-minute auto-refresh timer with live countdown (`Sync MM:SS`) in the footer.
- **Safety & Terminal Restoration**: RAII `TerminalGuard` and panic hook to restore raw mode and alternate screen on exit or error.
- **Offline Test Suite**: 8 unit and mock HTTP/UI tests in `tests/weather_tests.rs`.
- **Full Documentation Suite**: `README.md`, `ARCHITECTURE.md`, `API_INTEGRATION.md`, `UI_GUIDE.md`, `TESTING.md`, `BEGINNER_GUIDE.md`, `CREDITS.md`, and `LICENSE`.
