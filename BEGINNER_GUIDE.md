# Beginner's Guide to Rust (Through Rust Weather CLI)

> **Powered by Mohsinali Momin** | Also see [`ARCHITECTURE.md`](ARCHITECTURE.md) for system diagrams and [`CREDITS.md`](CREDITS.md) for developer credits.

Welcome! If you are brand new to Rust, this guide explains every major Rust concept used in **Rust Weather CLI** in plain, simple language—using real examples from this project.

---

## Part 1: Core Rust Concepts Used in This Project

### 1. Variables (`let` and `let mut`)
In Rust, variables are **immutable (cannot be changed)** by default. This prevents accidental bugs. If you want to change a variable later, you add the keyword `mut` (mutable).

```rust
let city = "Keshod";        // Immutable: cannot be reassigned
let mut cursor_pos = 0;     // Mutable: can be updated as the user types
cursor_pos += 1;
```

You can see mutable state in [`src/app.rs`](src/app.rs), where `App` tracks mutable fields like `search_input` and `is_loading`.

---

### 2. Data Types (`u8`, `u16`, `f64`, `bool`, `String`, `&str`)
Rust is **statically typed**, meaning every value has a known type at compile time:

- **Integers**:
  - `u8` (unsigned 8-bit integer, `0` to `255`) — used for humidity (`48%`) and rain probability (`80%`).
  - `u16` (unsigned 16-bit integer, `0` to `65535`) — used for WMO weather codes (`0`, `61`, `95`) and HTTP status codes (`200`, `404`).
  - `u64` — used for unique request IDs (`active_request_id`).
  - `usize` — used for array/list indexes (like `selected_day`).
- **Floating-Point Numbers**:
  - `f64` — decimal numbers used for temperatures (`29.4`), wind speed (`14.2`), and coordinates (`21.3005`).
- **Booleans**:
  - `bool` — `true` or `false` (used for `is_day`, `is_loading`, `should_quit`).
- **Strings (`String` vs `&str`)**:
  - `&str` (string slice): a borrowed, read-only view of text (like `"Clear Sky"`). Very lightweight!
  - `String`: an owned, growable text buffer stored in heap memory (like `search_input`, which grows/shrinks as you type).

---

### 3. Functions (`fn`)
Functions organize reusable logic. Parameters must declare their types, and `-> ReturnType` declares what the function gives back.

```rust
// Located in src/utils/formatting.rs
pub fn celsius_to_fahrenheit(temp_c: f64) -> f64 {
    (temp_c * 9.0 / 5.0) + 32.0
}
```

Notice there is no `return` keyword or semicolon on the last line! In Rust, the final expression without a semicolon is automatically returned.

---

### 4. Structs (`struct` and `impl`)
A `struct` groups related pieces of data together into a custom type—similar to a blueprint or class data fields in other languages. An `impl` block adds methods (functions attached to that struct).

```rust
// Located in src/models/location.rs
pub struct Location {
    pub name: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
}

impl Location {
    pub fn display_name(&self) -> String {
        format!("{}, {}", self.name, self.country)
    }
}
```

`pub` means **public** (other modules can access that field or method).

---

### 5. Enums (`enum` and `match`)
While a `struct` holds *all* its fields at once ("A and B and C"), an `enum` represents a value that can be **one of several variants** ("A or B or C"). Rust enums can even carry data inside each variant!

```rust
// Located in src/error.rs
pub enum WeatherError {
    Validation(String),
    CityNotFound(String),
    Timeout,
    ApiStatus { status: u16, context: String },
}
```

We inspect enums using `match`, and the Rust compiler forces us to handle **every possible variant** so nothing is forgotten:

```rust
match &app.status {
    AppStatus::Loading(msg) => { /* show spinner */ }
    AppStatus::Error(msg)   => { /* show coral red alert */ }
    AppStatus::Ready(msg)   => { /* show green dot */ }
    AppStatus::Idle(msg)    => { /* show standby prompt */ }
}
```

---

### 6. Vectors (`Vec<T>`)
A `Vec<T>` (vector) is a growable list of items of the same type `T`. In our app, the 5-day forecast is stored as `Vec<DailyForecast>` inside `WeatherReport` (`src/models/forecast.rs`), and iterated in `src/ui/forecast.rs` to draw 5 cards side by side.

---

### 7. Ownership
Ownership is Rust's superpower. Every value has **one single owner** variable at a time. When that variable goes out of scope (the function finishes), Rust frees the memory automatically—no garbage collector needed!

If you pass a `String` by value to a function, ownership *moves* into that function unless you borrow it or `.clone()` it:

```rust
let city = String::from("Keshod");
let copy = city.clone(); // Creates an independent duplicate when two owners are needed
```

---

### 8. Borrowing (`&T` and `&mut T`)
Instead of moving or cloning data every time you call a function, Rust lets you **borrow** it using references:

- `&T` (**shared / immutable borrow**): Many parts of your code can *read* the data simultaneously, e.g., `ui::render(frame, &app)` reads `app` to draw the screen without taking ownership or modifying it.
- `&mut T` (**exclusive / mutable borrow**): One place can *modify* the data safely, e.g., `app.handle_key_event(key)` takes `&mut self` so it can update `self.search_input`.

Rust's borrow checker enforces: *either multiple readers (`&T`), OR one writer (`&mut T`), never both at the same time.* That prevents data races!

---

### 9. `Result<T, E>` and `Option<T>`
Rust does not have `null` or exceptions. Instead, it uses two built-in enums:

- **`Option<T>`** — a value might exist (`Some(value)`) or be absent (`None`).
  - Example: `--city` in `CliArgs` is `Option<String>` because the user may launch `cargo run` without `--city`.
  - Example: Open-Meteo `admin1` (state/province) is `Option<String>` because small islands might not have a state name.
- **`Result<T, E>`** — an operation might succeed (`Ok(value)`) or fail (`Err(error)`).
  - Example: `validate_city_name("Keshod")` returns `Ok("Keshod")`, while `validate_city_name("")` returns `Err(WeatherError::Validation(...))`.

The **`?` operator** cleanly forwards errors upward without ugly nested `if` blocks:

```rust
let location = self.geocoding.search_city(city).await?;
// If search_city returned Err(...), this function immediately returns that Err!
```

Notice we avoid `.unwrap()` and `.expect()` in application code so missing JSON fields or network failures produce helpful UI messages instead of crashing!

---

### 10. Async and Await (`tokio`)
If our app fetched weather synchronously on the main UI thread, the terminal would freeze completely while waiting for Open-Meteo to respond.

With **`async fn`** and **`.await`**:
- `WeatherService::get_weather_for_city(&self, city: &str)` is an `async fn`.
- In `src/main.rs`, `tokio::spawn(...)` runs the HTTP request in the background.
- `tokio::select!` listens simultaneously for keyboard presses, completed HTTP responses, and the 120ms spinner tick—keeping the UI smooth and responsive at all times!

---

### 11. Modules (`mod`, `use`, `lib.rs`, `main.rs`)
Rather than dumping 1,500 lines into `main.rs`, Rust splits code into **modules**:
- `src/lib.rs` declares `pub mod api; pub mod ui; ...`, making our modules accessible to both `src/main.rs` and `tests/weather_tests.rs`.
- `mod.rs` inside folders like `src/ui/mod.rs` acts as the folder's entry point.
- `use` brings items from another module into scope (like `import` in Python or JavaScript).

---

### 12. Cargo and Dependencies (`Cargo.toml`)
**Cargo** is Rust's build system, package manager, test runner, and formatter all in one:
- **`Cargo.toml`** lists project metadata and external libraries (called **crates**), such as `ratatui`, `crossterm`, `reqwest`, `serde`, `clap`, `chrono`, and `tokio`.
- **`Cargo.lock`** records exact tested dependency versions so builds remain reproducible.
- Common Cargo commands: `cargo check`, `cargo run`, `cargo test`, `cargo fmt`, `cargo clippy`, `cargo build --release`.

---

## Part 2: Guide to Source Files in This Project

| File | What It Does |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | Starts Tokio, parses CLI args, enters raw terminal mode safely with `TerminalGuard`, spawns keyboard + HTTP tasks, and restores the terminal on exit. |
| [`src/lib.rs`](src/lib.rs) | Exposes all modules cleanly so integration tests (`tests/weather_tests.rs`) can import and test them. |
| [`src/cli.rs`](src/cli.rs) | Uses `clap` to parse `--city`, `--ascii`, `--help`, and `--version`, validating `--city` immediately. |
| [`src/config.rs`](src/config.rs) | Stores Open-Meteo HTTPS URLs, timeout durations, forecast day count (`5`), and Unicode/ASCII auto-detection. |
| [`src/error.rs`](src/error.rs) | Defines `WeatherError` and translates `reqwest` / `io` errors into clean, beginner-friendly messages. |
| [`src/app.rs`](src/app.rs) | Holds dashboard state (`search_input`, `InputMode`, `weather`, `selected_day`, `is_loading`) and processes keypresses. |
| [`src/api/mod.rs`](src/api/mod.rs) | Builds the shared `reqwest::Client` (HTTPS + timeouts) and provides `execute_json_request`. |
| [`src/api/geocoding.rs`](src/api/geocoding.rs) | Calls Open-Meteo `/v1/search` to turn a city name (like `"Keshod"`) into coordinates (`21.30°N, 70.25°E`). |
| [`src/api/weather.rs`](src/api/weather.rs) | Calls Open-Meteo `/v1/forecast` with `timezone=auto` and `forecast_days=5` to fetch live conditions and 5 daily summaries. |
| [`src/models/location.rs`](src/models/location.rs) | Defines `GeocodingResponse` (JSON) and `Location` (clean app data). |
| [`src/models/current_weather.rs`](src/models/current_weather.rs) | Safely converts `CurrentWeatherDto` JSON into `CurrentWeather`, guarding against missing fields. |
| [`src/models/forecast.rs`](src/models/forecast.rs) | Converts Open-Meteo's parallel daily arrays into `Vec<DailyForecast>` and bundles everything into `WeatherReport`. |
| [`src/services/weather_service.rs`](src/services/weather_service.rs) | Coordinates geocoding + forecast fetching and avoids redundant geocoding calls when refreshing an existing city. |
| [`src/ui/mod.rs`](src/ui/mod.rs) | Defines the dark-navy & neon-cyan `Theme` colors and calls every panel renderer. |
| [`src/ui/layout.rs`](src/ui/layout.rs) | Calculates responsive rectangles (`Rect`) for Header, Search, Current Weather, 5-Day Forecast, and Footer. |
| [`src/ui/header.rs`](src/ui/header.rs) | Draws the app title, condition icon, Open-Meteo badge, and live ticking clock. |
| [`src/ui/search.rs`](src/ui/search.rs) | Draws the search box, cursor, loading spinner, and error/success banner. |
| [`src/ui/current_weather.rs`](src/ui/current_weather.rs) | Draws either the welcome screen or the weather artwork hero + detailed metrics card. |
| [`src/ui/forecast.rs`](src/ui/forecast.rs) | Draws the 5 forecast cards with active selection highlighting and compact small-screen fallback. |
| [`src/ui/footer.rs`](src/ui/footer.rs) | Draws mode-aware keyboard shortcuts, Open-Meteo link, and live status badge. |
| [`src/utils/weather_codes.rs`](src/utils/weather_codes.rs) | Maps WMO weather codes (`0`–`99`) to descriptions, Unicode/ASCII icons, and 5-line ASCII weather art. |
| [`src/utils/formatting.rs`](src/utils/formatting.rs) | Validates city names and formats temperatures, wind speeds, humidity, coordinates, and dates. |
| [`tests/weather_tests.rs`](tests/weather_tests.rs) | Runs automated offline tests using mock JSON and local mock TCP servers (`TestBackend` for UI rendering too). |
