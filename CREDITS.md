# Project Credits & Attributions

## Developer & Creator

| Role | Name | Contribution |
| :--- | :--- | :--- |
| **Author & Lead Developer** | **Mohsinali Momin** | Application concept, project ownership, branding (*Powered by Mohsinali Momin*), architecture, Ratatui terminal dashboard design, Open-Meteo integration, async event handling, test suite, and documentation. |

---

## Branding & Attribution in the Application

- **Dashboard Header**: Displays `Powered by Mohsinali Momin` along with the active city and real-time clock.
- **Dashboard Footer**: Credits `Mohsinali Momin` and attributes live weather data to `Open-Meteo (open-meteo.com)`.
- **Package Metadata**: Listed in [`Cargo.toml`](Cargo.toml) (`authors = ["Mohsinali Momin"]`) and [`LICENSE`](LICENSE) (MIT License).

---

## Weather & Geocoding Data Provider

- **[Open-Meteo](https://open-meteo.com/)**
  - Provides free, keyless **Geocoding API** (`/v1/search`) and **Weather Forecast API** (`/v1/forecast`).
  - Weather data © Open-Meteo.com, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

---

## Open-Source Rust Ecosystem Credits

This application is built on top of open-source libraries created and maintained by the Rust community:

| Crate | Purpose | License |
| :--- | :--- | :--- |
| [`ratatui`](https://crates.io/crates/ratatui) | Terminal UI widgets, layouts, and frame rendering | MIT |
| [`crossterm`](https://crates.io/crates/crossterm) | Cross-platform raw mode, alternate screen, and keyboard events | MIT |
| [`tokio`](https://crates.io/crates/tokio) | Asynchronous runtime, tasks, channels, and timers | MIT |
| [`reqwest`](https://crates.io/crates/reqwest) | Asynchronous HTTP/HTTPS client | MIT OR Apache-2.0 |
| [`rustls`](https://crates.io/crates/rustls) & [`oxitls-rustcrypto-provider`](https://crates.io/crates/oxitls-rustcrypto-provider) | Pure-Rust TLS security layer | MIT OR Apache-2.0 / ISC |
| [`serde`](https://crates.io/crates/serde) & [`serde_json`](https://crates.io/crates/serde_json) | JSON deserialization for Open-Meteo responses | MIT OR Apache-2.0 |
| [`clap`](https://crates.io/crates/clap) | Command-line flag parsing (`--city`, `--ascii`, `--help`) | MIT OR Apache-2.0 |
| [`chrono`](https://crates.io/crates/chrono) | Local clock formatting and forecast calendar parsing | MIT OR Apache-2.0 |

---

## Project Documentation Index

- [`README.md`](README.md) — Overview, Windows setup, commands, and troubleshooting
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — System layers, data flow, and what each file/component does
- [`API_INTEGRATION.md`](API_INTEGRATION.md) — Open-Meteo endpoints, payloads, WMO codes, and TLS setup
- [`UI_GUIDE.md`](UI_GUIDE.md) — Dark-navy / neon-cyan dashboard design, layout, and shortcuts
- [`TESTING.md`](TESTING.md) — Offline unit tests, mock TCP servers, and UI `TestBackend` tests
- [`BEGINNER_GUIDE.md`](BEGINNER_GUIDE.md) — Rust concepts explained from zero experience
- [`CHANGELOG.md`](CHANGELOG.md) — Version history
