//! Interactive application state machine and event handling.

use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::config::{AUTO_REFRESH_SECS, AppConfig, TemperatureUnit};
use crate::error::WeatherError;
use crate::models::{Location, WeatherReport};
use crate::utils::formatting::validate_city_name;

const MAX_RECENT_CITIES: usize = 10;

/// Controls how keyboard input is interpreted by the dashboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    /// Typing into the City Search input field.
    Editing,
    /// Navigating the weather dashboard with single-key shortcuts.
    Normal,
}

/// High-level status message shown in the search feedback bar and footer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppStatus {
    Idle(String),
    Loading(String),
    Ready(String),
    Error(String),
}

/// Actions emitted by [`App::handle_key_event`] or [`App::check_auto_refresh`]
/// for the async main loop to execute.
#[derive(Debug, Clone, PartialEq)]
pub enum AppAction {
    None,
    FetchCity(String),
    RefreshLocation(Location),
}

/// Complete mutable state for the interactive Ratatui terminal UI.
#[derive(Debug, Clone)]
pub struct App {
    pub search_input: String,
    /// Character index (not byte index) of the text cursor inside `search_input`.
    pub cursor_position: usize,
    pub input_mode: InputMode,
    pub weather: Option<WeatherReport>,
    pub selected_day: usize,
    pub is_loading: bool,
    pub spinner_index: usize,
    pub status: AppStatus,
    pub ascii_icons: bool,
    pub temperature_unit: TemperatureUnit,
    pub recent_cities: Vec<String>,
    pub history_index: Option<usize>,
    pub draft_input: String,
    pub auto_refresh_interval: Duration,
    pub next_refresh_at: Option<Instant>,
    pub should_quit: bool,
    pub active_request_id: u64,
}

impl App {
    /// Creates initial application state from optional startup `--city` and `--ascii` flags.
    #[must_use]
    pub fn new(initial_city: Option<&str>, ascii_icons: bool) -> Self {
        let config = AppConfig {
            ascii_icons,
            ..AppConfig::default()
        };
        Self::from_config(initial_city, &config)
    }

    /// Creates initial application state using full [`AppConfig`] settings.
    #[must_use]
    pub fn from_config(initial_city: Option<&str>, config: &AppConfig) -> Self {
        match initial_city {
            Some(city) => Self {
                search_input: city.to_string(),
                cursor_position: city.chars().count(),
                input_mode: InputMode::Normal,
                weather: None,
                selected_day: 0,
                is_loading: true,
                spinner_index: 0,
                status: AppStatus::Loading(format!("Fetching live weather for \"{city}\"...")),
                ascii_icons: config.ascii_icons,
                temperature_unit: config.temperature_unit,
                recent_cities: Vec::new(),
                history_index: None,
                draft_input: String::new(),
                auto_refresh_interval: config.auto_refresh_interval,
                next_refresh_at: None,
                should_quit: false,
                active_request_id: 1,
            },
            None => Self {
                search_input: String::new(),
                cursor_position: 0,
                input_mode: InputMode::Editing,
                weather: None,
                selected_day: 0,
                is_loading: false,
                spinner_index: 0,
                status: AppStatus::Idle(
                    "Enter a city name above and press Enter to load live weather.".to_string(),
                ),
                ascii_icons: config.ascii_icons,
                temperature_unit: config.temperature_unit,
                recent_cities: Vec::new(),
                history_index: None,
                draft_input: String::new(),
                auto_refresh_interval: Duration::from_secs(AUTO_REFRESH_SECS)
                    .min(config.auto_refresh_interval),
                next_refresh_at: None,
                should_quit: false,
                active_request_id: 0,
            },
        }
    }

    /// Advances the loading spinner animation on each UI tick.
    pub fn on_tick(&mut self) {
        if self.is_loading {
            self.spinner_index = self.spinner_index.wrapping_add(1);
        }
    }

    /// Checks whether the background auto-refresh timer has elapsed and triggers a refresh.
    pub fn check_auto_refresh(&mut self) -> AppAction {
        if self.is_loading || self.auto_refresh_interval.is_zero() {
            return AppAction::None;
        }
        if let (Some(target), Some(report)) = (self.next_refresh_at, &self.weather)
            && Instant::now() >= target
        {
            return AppAction::RefreshLocation(report.location.clone());
        }
        AppAction::None
    }

    /// Returns whole seconds remaining until the next background refresh, if scheduled.
    #[must_use]
    pub fn auto_refresh_remaining_secs(&self) -> Option<u64> {
        let target = self.next_refresh_at?;
        let now = Instant::now();
        Some(target.saturating_duration_since(now).as_secs())
    }

    /// Marks an outgoing API request as in-flight and returns its unique request ID.
    pub fn start_loading(&mut self, message: impl Into<String>) -> u64 {
        self.active_request_id = self.active_request_id.wrapping_add(1);
        self.is_loading = true;
        self.spinner_index = 0;
        self.next_refresh_at = None;
        self.status = AppStatus::Loading(message.into());
        self.active_request_id
    }

    /// Applies a successfully fetched [`WeatherReport`] if its request ID is still current.
    pub fn on_weather_loaded(&mut self, request_id: u64, report: WeatherReport) {
        if request_id != self.active_request_id {
            return;
        }
        let location_label = report.location.display_name();
        let coords = format!(
            "{:.2}, {:.2}",
            report.location.latitude, report.location.longitude
        );
        self.record_recent_city(&report.location.name);
        self.search_input = report.location.name.clone();
        self.cursor_position = self.search_input.chars().count();
        self.history_index = None;
        self.draft_input.clear();
        self.weather = Some(report);
        self.selected_day = 0;
        self.is_loading = false;
        self.input_mode = InputMode::Normal;
        self.next_refresh_at = Some(Instant::now() + self.auto_refresh_interval);
        self.status = AppStatus::Ready(format!(
            "Live weather loaded for {location_label} ({coords})"
        ));
    }

    /// Records a weather lookup failure if its request ID is still current.
    ///
    /// Automatically re-focuses the search bar when no weather is loaded yet or when
    /// the city name was not found, so the user can correct typos immediately.
    pub fn on_weather_error(&mut self, request_id: u64, error: &WeatherError) {
        if request_id != self.active_request_id {
            return;
        }
        self.is_loading = false;
        self.status = AppStatus::Error(error.user_message());

        if self.weather.is_some() {
            self.next_refresh_at = Some(Instant::now() + self.auto_refresh_interval);
        }

        if self.weather.is_none() || matches!(error, WeatherError::CityNotFound(_)) {
            self.input_mode = InputMode::Editing;
            self.cursor_position = self.search_input.chars().count();
        }
    }

    /// Processes a terminal key press and returns any async action to launch.
    pub fn handle_key_event(&mut self, key: KeyEvent) -> AppAction {
        // Ctrl+C exits immediately from any mode.
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
        {
            self.should_quit = true;
            return AppAction::None;
        }

        // F5 refreshes current location from any mode.
        if key.code == KeyCode::F(5) {
            return self.trigger_refresh();
        }

        match self.input_mode {
            InputMode::Editing => self.handle_editing_key(key),
            InputMode::Normal => self.handle_normal_key(key),
        }
    }

    fn handle_editing_key(&mut self, key: KeyEvent) -> AppAction {
        match key.code {
            KeyCode::Enter => self.submit_search(),
            KeyCode::Tab => {
                self.input_mode = InputMode::Normal;
                AppAction::None
            }
            KeyCode::Esc => {
                if self.weather.is_some() {
                    self.input_mode = InputMode::Normal;
                    self.status = AppStatus::Idle(
                        "Search cancelled — press / to search or Q/Esc again to exit.".to_string(),
                    );
                } else {
                    self.should_quit = true;
                }
                AppAction::None
            }
            KeyCode::Up => {
                self.history_prev();
                AppAction::None
            }
            KeyCode::Down => {
                self.history_next();
                AppAction::None
            }
            KeyCode::Backspace => {
                self.history_index = None;
                self.delete_char_before_cursor();
                AppAction::None
            }
            KeyCode::Delete => {
                self.history_index = None;
                self.delete_char_at_cursor();
                AppAction::None
            }
            KeyCode::Left => {
                self.cursor_position = self.cursor_position.saturating_sub(1);
                AppAction::None
            }
            KeyCode::Right => {
                let len = self.search_input.chars().count();
                if self.cursor_position < len {
                    self.cursor_position += 1;
                }
                AppAction::None
            }
            KeyCode::Home => {
                self.cursor_position = 0;
                AppAction::None
            }
            KeyCode::End => {
                self.cursor_position = self.search_input.chars().count();
                AppAction::None
            }
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.history_index = None;
                self.insert_char_at_cursor(c);
                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn handle_normal_key(&mut self, key: KeyEvent) -> AppAction {
        match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                self.should_quit = true;
                AppAction::None
            }
            KeyCode::Char('/') | KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Tab => {
                self.focus_search();
                AppAction::None
            }
            KeyCode::Enter => {
                if self.search_input.trim().is_empty() {
                    self.focus_search();
                    AppAction::None
                } else {
                    self.submit_search()
                }
            }
            KeyCode::Char('r') | KeyCode::Char('R') => self.trigger_refresh(),
            KeyCode::Char('u') | KeyCode::Char('U') => {
                self.temperature_unit = self.temperature_unit.toggled();
                let unit_label = self.temperature_unit.label(self.ascii_icons);
                self.status =
                    AppStatus::Idle(format!("Switched temperature unit to {unit_label}."));
                AppAction::None
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                self.ascii_icons = !self.ascii_icons;
                let mode_label = if self.ascii_icons { "ASCII" } else { "Unicode" };
                self.status =
                    AppStatus::Idle(format!("Switched weather icons to {mode_label} mode."));
                AppAction::None
            }
            KeyCode::Left => {
                self.selected_day = self.selected_day.saturating_sub(1);
                AppAction::None
            }
            KeyCode::Right => {
                if let Some(report) = &self.weather
                    && !report.forecast.is_empty()
                {
                    let max_idx = report.forecast.len() - 1;
                    self.selected_day = (self.selected_day + 1).min(max_idx);
                }
                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn focus_search(&mut self) {
        self.input_mode = InputMode::Editing;
        self.history_index = None;
        self.cursor_position = self.search_input.chars().count();
    }

    fn record_recent_city(&mut self, city: &str) {
        let trimmed = city.trim();
        if trimmed.is_empty() {
            return;
        }
        self.recent_cities
            .retain(|existing| !existing.eq_ignore_ascii_case(trimmed));
        self.recent_cities.insert(0, trimmed.to_string());
        self.recent_cities.truncate(MAX_RECENT_CITIES);
    }

    fn history_prev(&mut self) {
        if self.recent_cities.is_empty() {
            return;
        }
        let next_idx = match self.history_index {
            None => {
                self.draft_input = self.search_input.clone();
                0
            }
            Some(idx) => (idx + 1).min(self.recent_cities.len() - 1),
        };
        self.history_index = Some(next_idx);
        self.search_input = self.recent_cities[next_idx].clone();
        self.cursor_position = self.search_input.chars().count();
    }

    fn history_next(&mut self) {
        let Some(idx) = self.history_index else {
            return;
        };
        if idx == 0 {
            self.history_index = None;
            self.search_input = self.draft_input.clone();
        } else {
            let prev_idx = idx - 1;
            self.history_index = Some(prev_idx);
            self.search_input = self.recent_cities[prev_idx].clone();
        }
        self.cursor_position = self.search_input.chars().count();
    }

    fn submit_search(&mut self) -> AppAction {
        match validate_city_name(&self.search_input) {
            Ok(valid_city) => {
                self.search_input = valid_city.clone();
                self.cursor_position = valid_city.chars().count();
                self.history_index = None;
                self.input_mode = InputMode::Normal;
                AppAction::FetchCity(valid_city)
            }
            Err(err) => {
                self.input_mode = InputMode::Editing;
                self.status = AppStatus::Error(err.user_message());
                AppAction::None
            }
        }
    }

    fn trigger_refresh(&mut self) -> AppAction {
        if let Some(report) = &self.weather {
            return AppAction::RefreshLocation(report.location.clone());
        }
        if !self.search_input.trim().is_empty() {
            return self.submit_search();
        }
        self.status = AppStatus::Error(
            "No city selected yet. Press / to type a city name first.".to_string(),
        );
        AppAction::None
    }

    fn byte_index_for_cursor(&self) -> usize {
        self.search_input
            .char_indices()
            .nth(self.cursor_position)
            .map_or(self.search_input.len(), |(idx, _)| idx)
    }

    fn insert_char_at_cursor(&mut self, c: char) {
        if self.search_input.chars().count() >= crate::config::MAX_CITY_INPUT_LEN {
            self.status = AppStatus::Error(format!(
                "Maximum city length ({}) reached.",
                crate::config::MAX_CITY_INPUT_LEN
            ));
            return;
        }
        let byte_idx = self.byte_index_for_cursor();
        self.search_input.insert(byte_idx, c);
        self.cursor_position += 1;
    }

    fn delete_char_before_cursor(&mut self) {
        if self.cursor_position == 0 {
            return;
        }
        let target_char = self.cursor_position - 1;
        if let Some((byte_idx, _)) = self.search_input.char_indices().nth(target_char) {
            self.search_input.remove(byte_idx);
            self.cursor_position = target_char;
        }
    }

    fn delete_char_at_cursor(&mut self) {
        let byte_idx = self.byte_index_for_cursor();
        if byte_idx < self.search_input.len() {
            self.search_input.remove(byte_idx);
        }
    }
}
