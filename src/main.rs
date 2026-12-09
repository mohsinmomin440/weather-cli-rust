//! Application entry point, terminal lifecycle management, and async event loop.

use std::io::{self, Stdout};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use clap::Parser;
use crossterm::event::{self, Event, KeyEvent, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use tokio::sync::mpsc;

use rust_weather_cli::app::{App, AppAction};
use rust_weather_cli::cli::CliArgs;
use rust_weather_cli::config::{AppConfig, UI_TICK_MS};
use rust_weather_cli::error::{AppResult, WeatherError};
use rust_weather_cli::models::{Location, WeatherReport};
use rust_weather_cli::services::WeatherService;
use rust_weather_cli::ui;

enum UiInput {
    Key(KeyEvent),
    Resize,
}

struct FetchOutcome {
    request_id: u64,
    result: AppResult<WeatherReport>,
}

/// Ensures the terminal is always restored even on early returns or errors.
struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn enter() -> AppResult<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;
        terminal.clear()?;
        Ok(Self { terminal })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(self.terminal.backend_mut(), LeaveAlternateScreen);
        let _ = self.terminal.show_cursor();
    }
}

fn install_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen);
        original_hook(panic_info);
    }));
}

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("Error: {}", err.user_message());
        std::process::exit(1);
    }
}

async fn run() -> AppResult<()> {
    let args = CliArgs::parse();
    let config = AppConfig::default()
        .with_ascii_icons(args.ascii)
        .with_temperature_unit(args.unit);
    let service = WeatherService::new(&config)?;
    let mut app = App::from_config(args.city.as_deref(), &config);

    install_panic_hook();
    let mut guard = TerminalGuard::enter()?;

    let (input_tx, mut input_rx) = mpsc::unbounded_channel::<UiInput>();
    let (weather_tx, mut weather_rx) = mpsc::unbounded_channel::<FetchOutcome>();

    // Dedicated OS thread for terminal input so Crossterm polling never stalls Tokio tasks.
    let stop_input = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop_input);
    let input_handle = std::thread::spawn(move || {
        while !stop_flag.load(Ordering::Relaxed) {
            match event::poll(Duration::from_millis(80)) {
                Ok(true) => match event::read() {
                    Ok(Event::Key(key)) if key.kind != KeyEventKind::Release => {
                        if input_tx.send(UiInput::Key(key)).is_err() {
                            break;
                        }
                    }
                    Ok(Event::Resize(_, _)) => {
                        if input_tx.send(UiInput::Resize).is_err() {
                            break;
                        }
                    }
                    Ok(_) => {}
                    Err(_) => break,
                },
                Ok(false) => {}
                Err(_) => break,
            }
        }
    });

    // If --city was supplied via CLI, immediately dispatch its initial API lookup.
    if let Some(city) = args.city {
        let req_id = app.start_loading(format!("Fetching live weather for \"{city}\"..."));
        spawn_city_fetch(service.clone(), weather_tx.clone(), req_id, city);
    }

    let mut tick_interval = tokio::time::interval(Duration::from_millis(UI_TICK_MS));
    guard
        .terminal
        .draw(|frame| ui::render(frame, &app))
        .map_err(|e| WeatherError::Terminal(e.to_string()))?;

    while !app.should_quit {
        tokio::select! {
            Some(input) = input_rx.recv() => {
                match input {
                    UiInput::Key(key) => {
                        match app.handle_key_event(key) {
                            AppAction::FetchCity(city) => {
                                let req_id = app.start_loading(format!("Fetching live weather for \"{city}\"..."));
                                spawn_city_fetch(service.clone(), weather_tx.clone(), req_id, city);
                            }
                            AppAction::RefreshLocation(location) => {
                                let name = location.display_name();
                                let req_id = app.start_loading(format!("Refreshing weather for {name}..."));
                                spawn_location_refresh(service.clone(), weather_tx.clone(), req_id, location);
                            }
                            AppAction::None => {}
                        }
                    }
                    UiInput::Resize => {}
                }
            }
            Some(outcome) = weather_rx.recv() => {
                match outcome.result {
                    Ok(report) => app.on_weather_loaded(outcome.request_id, report),
                    Err(err) => app.on_weather_error(outcome.request_id, &err),
                }
            }
            _ = tick_interval.tick() => {
                app.on_tick();
                if let AppAction::RefreshLocation(location) = app.check_auto_refresh() {
                    let name = location.display_name();
                    let req_id = app.start_loading(format!("Auto-refreshing weather for {name}..."));
                    spawn_location_refresh(service.clone(), weather_tx.clone(), req_id, location);
                }
            }
        }

        if app.should_quit {
            break;
        }

        guard
            .terminal
            .draw(|frame| ui::render(frame, &app))
            .map_err(|e| WeatherError::Terminal(e.to_string()))?;
    }

    stop_input.store(true, Ordering::Relaxed);
    drop(guard);
    let _ = input_handle.join();
    Ok(())
}

fn spawn_city_fetch(
    service: WeatherService,
    tx: mpsc::UnboundedSender<FetchOutcome>,
    request_id: u64,
    city: String,
) {
    tokio::spawn(async move {
        let result = service.get_weather_for_city(&city).await;
        let _ = tx.send(FetchOutcome { request_id, result });
    });
}

fn spawn_location_refresh(
    service: WeatherService,
    tx: mpsc::UnboundedSender<FetchOutcome>,
    request_id: u64,
    location: Location,
) {
    tokio::spawn(async move {
        let result = service.refresh_weather(&location).await;
        let _ = tx.send(FetchOutcome { request_id, result });
    });
}
