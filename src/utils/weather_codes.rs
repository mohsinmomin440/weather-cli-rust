//! WMO weather interpretation codes, descriptions, icons, and hero artwork.
//!
//! Open-Meteo reports weather conditions using standard WMO codes (0–99).
//! This module maps those numeric codes into readable descriptions and
//! terminal-safe Unicode icons (with an ASCII fallback mode).

/// High-level weather group used for selecting icons, colors, and hero artwork.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherCategory {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Drizzle,
    Rain,
    Snow,
    Thunderstorm,
    Unknown,
}

/// Human-readable interpretation of a WMO weather code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherInfo {
    pub code: u16,
    pub description: &'static str,
    pub short_label: &'static str,
    pub category: WeatherCategory,
}

/// Converts a numeric Open-Meteo WMO weather code into a structured description.
#[must_use]
pub fn interpret_weather_code(code: u16) -> WeatherInfo {
    let (description, short_label, category) = match code {
        0 => ("Clear Sky", "Clear", WeatherCategory::Clear),
        1 => ("Mainly Clear", "M. Clear", WeatherCategory::Clear),
        2 => ("Partly Cloudy", "P. Cloudy", WeatherCategory::PartlyCloudy),
        3 => ("Overcast", "Overcast", WeatherCategory::Cloudy),
        45 => ("Fog", "Fog", WeatherCategory::Fog),
        48 => ("Depositing Rime Fog", "Rime Fog", WeatherCategory::Fog),
        51 => ("Light Drizzle", "L. Drizzle", WeatherCategory::Drizzle),
        53 => ("Moderate Drizzle", "Drizzle", WeatherCategory::Drizzle),
        55 => ("Dense Drizzle", "H. Drizzle", WeatherCategory::Drizzle),
        56 => (
            "Light Freezing Drizzle",
            "Frz Driz",
            WeatherCategory::Drizzle,
        ),
        57 => (
            "Dense Freezing Drizzle",
            "Frz Driz",
            WeatherCategory::Drizzle,
        ),
        61 => ("Slight Rain", "Light Rain", WeatherCategory::Rain),
        63 => ("Moderate Rain", "Rain", WeatherCategory::Rain),
        65 => ("Heavy Rain", "Heavy Rain", WeatherCategory::Rain),
        66 => ("Light Freezing Rain", "Frz Rain", WeatherCategory::Rain),
        67 => ("Heavy Freezing Rain", "Frz Rain", WeatherCategory::Rain),
        71 => ("Slight Snow Fall", "Light Snow", WeatherCategory::Snow),
        73 => ("Moderate Snow Fall", "Snow", WeatherCategory::Snow),
        75 => ("Heavy Snow Fall", "Heavy Snow", WeatherCategory::Snow),
        77 => ("Snow Grains", "Snow Grains", WeatherCategory::Snow),
        80 => ("Slight Rain Showers", "Showers", WeatherCategory::Rain),
        81 => ("Moderate Rain Showers", "Showers", WeatherCategory::Rain),
        82 => ("Violent Rain Showers", "Storm Rain", WeatherCategory::Rain),
        85 => ("Slight Snow Showers", "Snow Shwr", WeatherCategory::Snow),
        86 => ("Heavy Snow Showers", "Snow Shwr", WeatherCategory::Snow),
        95 => ("Thunderstorm", "T-Storm", WeatherCategory::Thunderstorm),
        96 => (
            "Thunderstorm & Slight Hail",
            "Hail Storm",
            WeatherCategory::Thunderstorm,
        ),
        99 => (
            "Thunderstorm & Heavy Hail",
            "Hail Storm",
            WeatherCategory::Thunderstorm,
        ),
        _ => ("Unknown Condition", "Unknown", WeatherCategory::Unknown),
    };

    WeatherInfo {
        code,
        description,
        short_label,
        category,
    }
}

/// Returns a compact weather symbol suitable for dashboard cards and headers.
///
/// Symbols avoid variation selector `U+FE0F` so column width stays consistent
/// across Windows Terminal, PowerShell, and Unix terminals.
#[must_use]
pub fn weather_icon(category: WeatherCategory, is_day: bool, ascii: bool) -> &'static str {
    if ascii {
        return match (category, is_day) {
            (WeatherCategory::Clear, true) => "[SUN]",
            (WeatherCategory::Clear, false) => "[MOON]",
            (WeatherCategory::PartlyCloudy, true) => "[SUN/CLD]",
            (WeatherCategory::PartlyCloudy, false) => "[CLD/NT]",
            (WeatherCategory::Cloudy, _) => "[CLOUD]",
            (WeatherCategory::Fog, _) => "[FOG]",
            (WeatherCategory::Drizzle, _) => "[DRIZ]",
            (WeatherCategory::Rain, _) => "[RAIN]",
            (WeatherCategory::Snow, _) => "[SNOW]",
            (WeatherCategory::Thunderstorm, _) => "[STORM]",
            (WeatherCategory::Unknown, _) => "[?]",
        };
    }

    match (category, is_day) {
        (WeatherCategory::Clear, true) => "☀",
        (WeatherCategory::Clear, false) => "☾",
        (WeatherCategory::PartlyCloudy, true) => "⛅",
        (WeatherCategory::PartlyCloudy, false) => "☁",
        (WeatherCategory::Cloudy, _) => "☁",
        (WeatherCategory::Fog, _) => "≋",
        (WeatherCategory::Drizzle, _) => "☂",
        (WeatherCategory::Rain, _) => "☔",
        (WeatherCategory::Snow, _) => "❄",
        (WeatherCategory::Thunderstorm, _) => "⚡",
        (WeatherCategory::Unknown, _) => "◆",
    }
}

/// Returns a 5-line terminal artwork illustration for the Current Weather hero panel.
#[must_use]
pub fn weather_art(category: WeatherCategory, is_day: bool, ascii: bool) -> [&'static str; 5] {
    if ascii {
        return match (category, is_day) {
            (WeatherCategory::Clear, true) => [
                r"   \   /   ",
                r"    .-.    ",
                r" - (   ) - ",
                r"    `-'    ",
                r"   /   \   ",
            ],
            (WeatherCategory::Clear, false) => [
                r"   _..._   ",
                r" .'  _.'   ",
                r"/   /   *  ",
                r"\   \  *   ",
                r" `._ `._   ",
            ],
            (WeatherCategory::PartlyCloudy, true) => [
                r"  \  /     ",
                r"_ /''.-.   ",
                r"  \_(   ). ",
                r"  /(___(__)",
                r"           ",
            ],
            (WeatherCategory::PartlyCloudy, false) | (WeatherCategory::Cloudy, _) => [
                r"           ",
                r"    .--.   ",
                r" .-(    ). ",
                r"(___.__)__)",
                r"           ",
            ],
            (WeatherCategory::Fog, _) => [
                r"           ",
                r" _ - _ - _ ",
                r"  _ - _ -  ",
                r" _ - _ - _ ",
                r"           ",
            ],
            (WeatherCategory::Drizzle, _) => [
                r"    .--.   ",
                r" .-(    ). ",
                r"(___.__)__)",
                r"  '  '  '  ",
                r" '  '  '   ",
            ],
            (WeatherCategory::Rain, _) => [
                r"    .--.   ",
                r" .-(    ). ",
                r"(___.__)__)",
                r" ,',',',', ",
                r" ,',',',', ",
            ],
            (WeatherCategory::Snow, _) => [
                r"    .--.   ",
                r" .-(    ). ",
                r"(___.__)__)",
                r"  *  *  *  ",
                r" *  *  *   ",
            ],
            (WeatherCategory::Thunderstorm, _) => [
                r"    .--.   ",
                r" .-(    ). ",
                r"(___.__)__)",
                r"   /_/ /_/ ",
                r"  /   /    ",
            ],
            (WeatherCategory::Unknown, _) => [
                r"   .---.   ",
                r"  /  ?  \  ",
                r"  \     /  ",
                r"   '---'   ",
                r"           ",
            ],
        };
    }

    match (category, is_day) {
        (WeatherCategory::Clear, true) => [
            r"   \   /   ",
            r"    .-.    ",
            r" ― (   ) ― ",
            r"    `-'    ",
            r"   /   \   ",
        ],
        (WeatherCategory::Clear, false) => [
            r"   _..._   ",
            r" .'  _.'   ",
            r"/   /   ✦  ",
            r"\   \  ✦   ",
            r" `._ `._   ",
        ],
        (WeatherCategory::PartlyCloudy, true) => [
            r"  \  /     ",
            r#"_ /"".-.   "#,
            r"  \_(   ). ",
            r"  /(___(__)",
            r"           ",
        ],
        (WeatherCategory::PartlyCloudy, false) | (WeatherCategory::Cloudy, _) => [
            r"           ",
            r"    .--.   ",
            r" .-(    ). ",
            r"(___.__)__)",
            r"           ",
        ],
        (WeatherCategory::Fog, _) => [
            r"           ",
            r" ≈ ― ≈ ― ≈ ",
            r"  ― ≈ ― ≈  ",
            r" ≈ ― ≈ ― ≈ ",
            r"           ",
        ],
        (WeatherCategory::Drizzle, _) => [
            r"    .--.   ",
            r" .-(    ). ",
            r"(___.__)__)",
            r"  ‚  ʻ  ‚  ",
            r" ʻ  ‚  ʻ   ",
        ],
        (WeatherCategory::Rain, _) => [
            r"    .--.   ",
            r" .-(    ). ",
            r"(___.__)__)",
            r" ‚ʻ‚ʻ‚ʻ‚ʻ  ",
            r" ‚ʻ‚ʻ‚ʻ‚ʻ  ",
        ],
        (WeatherCategory::Snow, _) => [
            r"    .--.   ",
            r" .-(    ). ",
            r"(___.__)__)",
            r"  ❄  *  ❄  ",
            r" *  ❄  *   ",
        ],
        (WeatherCategory::Thunderstorm, _) => [
            r"    .--.   ",
            r" .-(    ). ",
            r"(___.__)__)",
            r"  ‚⚡ ‚ ⚡  ",
            r"  ⚡  ʻ  ‚  ",
        ],
        (WeatherCategory::Unknown, _) => [
            r"   ╭───╮   ",
            r"   │ ? │   ",
            r"   ╰───╯   ",
            r"           ",
            r"           ",
        ],
    }
}
