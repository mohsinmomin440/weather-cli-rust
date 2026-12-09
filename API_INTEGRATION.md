# Open-Meteo API Integration Guide

> **Powered by Mohsinali Momin** | Weather Data by [Open-Meteo](https://open-meteo.com/)

This guide documents how **Rust Weather CLI** communicates with Open-Meteo over HTTPS without requiring any API key or credentials.

---

## 1. Endpoints Used

| Purpose | HTTPS Endpoint | Configured In |
| :--- | :--- | :--- |
| **City Geocoding** | `https://geocoding-api.open-meteo.com/v1/search` | [`src/config.rs`](src/config.rs) |
| **Current & 5-Day Weather** | `https://api.open-meteo.com/v1/forecast` | [`src/config.rs`](src/config.rs) |

- **No API key required**: Zero secrets are stored in code or disk.
- **Timeouts**: `10s` total request timeout and `5s` TCP/TLS connect timeout (`build_http_client` in [`src/api/mod.rs`](src/api/mod.rs)).
- **Shared HTTP Pool**: One `reqwest::Client` instance is created in `WeatherService::new` and shared between `GeocodingClient` and `WeatherClient`.

---

## 2. Step 1: City Geocoding (`/v1/search`)

Handled by [`GeocodingClient::search_city`](src/api/geocoding.rs):

### Query Parameters Sent
```text
GET https://geocoding-api.open-meteo.com/v1/search
  ?name=<city_query>
  &count=8
  &language=en
  &format=json
```

### Smart Hint Support (`"City, Country"`)
If the user types `"Keshod, India"`, `split_city_and_hint` splits it into:
- Search term: `"Keshod"`
- Region/Country filter hint: `"India"`

Candidate results returned by Open-Meteo are filtered by `country`, `country_code`, or `admin1` (if provided), then sorted by exact case-insensitive name match and population.

### Sample Geocoding JSON Payload
```json
{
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
  ]
}
```

If Open-Meteo omits `results` or returns an empty array `[]`, the client returns `WeatherError::CityNotFound`.

---

## 3. Step 2: Current Weather & 5-Day Forecast (`/v1/forecast`)

Handled by [`WeatherClient::fetch_weather`](src/api/weather.rs):

### Query Parameters Sent
```text
GET https://api.open-meteo.com/v1/forecast
  ?latitude=21.3005
  &longitude=70.2495
  &current=temperature_2m,relative_humidity_2m,apparent_temperature,precipitation,weather_code,wind_speed_10m,wind_direction_10m,is_day
  &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,wind_speed_10m_max,sunrise,sunset,uv_index_max
  &timezone=auto
  &forecast_days=5
```

### Field Mapping

| Open-Meteo Field | Domain Struct Field | Display Usage |
| :--- | :--- | :--- |
| `current.temperature_2m` | `CurrentWeather::temperature_c` | Hero temperature (°C & °F) |
| `current.apparent_temperature` | `CurrentWeather::apparent_temperature_c` | `Feels Like` metric |
| `current.relative_humidity_2m` | `CurrentWeather::humidity_percent` | `Humidity` percentage + gauge bar |
| `current.wind_speed_10m` | `CurrentWeather::wind_speed_kmh` | `Wind Speed` (`km/h`) |
| `current.wind_direction_10m` | `CurrentWeather::wind_direction_deg` | Compass direction (`N`, `NE`, `NW`, etc.) |
| `current.precipitation` | `CurrentWeather::precipitation_mm` | `Precipitation` (`mm`) |
| `current.weather_code` | `CurrentWeather::weather_code` | Condition label, icon, and 5-line art |
| `current.is_day` | `CurrentWeather::is_day` | Day vs Night icon (`☀` vs `☾`) & label |
| `daily.time` | `DailyForecast::date` | Forecast card header (`Wed, Dec 09`) |
| `daily.weather_code` | `DailyForecast::weather_code` | Forecast card icon & short condition |
| `daily.temperature_2m_max` | `DailyForecast::temp_max_c` | Daily high (`▲`) |
| `daily.temperature_2m_min` | `DailyForecast::temp_min_c` | Daily low (`▼`) |
| `daily.precipitation_probability_max` | `DailyForecast::precipitation_probability` | Rain chance (`☂ %`) |
| `daily.wind_speed_10m_max` | `DailyForecast::wind_speed_max_kmh` | Card wind speed & selected-day title |
| `daily.sunrise` / `daily.sunset` | `DailyForecast::sunrise` / `sunset` | Sunrise & sunset times (`07:10 - 17:58`) |
| `daily.uv_index_max` | `DailyForecast::uv_index_max` | Peak UV index + level (`6.4 (High)`) |

---

## 4. Safe JSON Handling & Error Resilience

Defined in [`src/models/current_weather.rs`](src/models/current_weather.rs) and [`src/models/forecast.rs`](src/models/forecast.rs):

- Optional DTO fields (`Option<...>`) protect against `null` values in Open-Meteo `daily` arrays or omitted metadata (`admin1`, `country`).
- Missing core fields (`current.temperature_2m`, `current.weather_code`, or `daily.temperature_2m_max`) return a clean `WeatherError::Parse` instead of panicking.
- Non-2xx HTTP responses map to `WeatherError::ApiStatus { status, context }`.
- Connection resets, DNS failures, and request timeouts map cleanly to `WeatherError::Network` or `WeatherError::Timeout`.

---

## 5. WMO Weather Interpretation Codes (`src/utils/weather_codes.rs`)

| Code(s) | Description | Category | Unicode Icon | ASCII Icon |
| :--- | :--- | :--- | :---: | :--- |
| `0` | Clear Sky | `Clear` | `☀` (day) / `☾` (night) | `[SUN]` / `[MOON]` |
| `1` | Mainly Clear | `Clear` | `☀` / `☾` | `[SUN]` / `[MOON]` |
| `2` | Partly Cloudy | `PartlyCloudy` | `⛅` (day) / `☁` (night) | `[SUN/CLD]` / `[CLD/NT]` |
| `3` | Overcast | `Cloudy` | `☁` | `[CLOUD]` |
| `45`, `48` | Fog / Rime Fog | `Fog` | `≋` | `[FOG]` |
| `51`, `53`, `55`, `56`, `57` | Drizzle / Freezing Drizzle | `Drizzle` | `☂` | `[DRIZ]` |
| `61`, `63`, `65`, `66`, `67`, `80`–`82` | Rain / Freezing Rain / Showers | `Rain` | `☔` | `[RAIN]` |
| `71`, `73`, `75`, `77`, `85`, `86` | Snow Fall / Snow Grains / Showers | `Snow` | `❄` | `[SNOW]` |
| `95`, `96`, `99` | Thunderstorm / Hail | `Thunderstorm` | `⚡` | `[STORM]` |
| Any other | Unknown Condition | `Unknown` | `◆` | `[?]` |
