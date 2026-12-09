//! Domain models and Open-Meteo API response data transfer objects (DTOs).

pub mod current_weather;
pub mod forecast;
pub mod location;

pub use current_weather::{CurrentWeather, CurrentWeatherDto};
pub use forecast::{DailyForecast, DailyForecastDto, WeatherApiResponse, WeatherReport};
pub use location::{GeocodingResponse, GeocodingResult, Location};
