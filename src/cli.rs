//! Command-line argument definition and validation powered by `clap`.

use clap::Parser;

use crate::config::{APP_NAME, APP_TAGLINE, TemperatureUnit};
use crate::utils::formatting::validate_city_name;

/// Command-line options supported by Rust Weather CLI.
#[derive(Debug, Clone, Parser, PartialEq, Eq)]
#[command(
    name = "rust-weather-cli",
    author,
    version,
    about = format!("{APP_NAME} — {APP_TAGLINE}"),
    long_about = "Rust Weather CLI (Powered by Mohsinali Momin) launches an interactive dark-navy & neon-cyan terminal weather dashboard with live Open-Meteo data. Provide --city to load a city immediately, or run with no arguments to enter a city interactively."
)]
pub struct CliArgs {
    /// Optional city name to fetch and display immediately on startup.
    #[arg(
        short,
        long,
        value_name = "CITY",
        value_parser = parse_city_arg,
        help = "City name to look up immediately (e.g., --city Keshod)"
    )]
    pub city: Option<String>,

    /// Temperature unit used across current weather and forecast cards.
    #[arg(
        short,
        long,
        value_enum,
        default_value_t = TemperatureUnit::Celsius,
        help = "Temperature display unit (celsius or fahrenheit)"
    )]
    pub unit: TemperatureUnit,

    /// Use plain ASCII weather icons instead of Unicode symbols.
    #[arg(
        long,
        help = "Use ASCII icons instead of Unicode symbols (useful for legacy terminals)"
    )]
    pub ascii: bool,
}

/// Validates `--city` input at argument parsing time so invalid queries fail fast.
fn parse_city_arg(raw: &str) -> Result<String, String> {
    validate_city_name(raw).map_err(|err| err.user_message())
}
