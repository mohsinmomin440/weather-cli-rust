//! Terminal dashboard rendering and visual design system.

pub mod current_weather;
pub mod footer;
pub mod forecast;
pub mod header;
pub mod layout;
pub mod search;

use ratatui::Frame;
use ratatui::layout::Alignment;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};

use crate::app::App;
use crate::utils::weather_codes::WeatherCategory;

/// Dark-navy & neon-cyan color palette used across all dashboard panels.
pub struct Theme;

impl Theme {
    pub const BG_CANVAS: Color = Color::Rgb(8, 13, 28);
    pub const BG_PANEL: Color = Color::Rgb(13, 22, 44);
    pub const BG_CARD: Color = Color::Rgb(18, 31, 60);
    pub const BG_CARD_ACTIVE: Color = Color::Rgb(24, 46, 86);

    pub const BORDER_MUTED: Color = Color::Rgb(38, 66, 118);
    pub const BORDER_BLUE: Color = Color::Rgb(56, 189, 248);
    pub const BORDER_CYAN: Color = Color::Rgb(0, 229, 255);

    pub const TEXT_PRIMARY: Color = Color::Rgb(236, 244, 255);
    pub const TEXT_SECONDARY: Color = Color::Rgb(142, 169, 212);
    pub const TEXT_MUTED: Color = Color::Rgb(92, 118, 160);

    pub const ACCENT_CYAN: Color = Color::Rgb(0, 229, 255);
    pub const ACCENT_BLUE: Color = Color::Rgb(56, 189, 248);
    pub const TEMP_WARM: Color = Color::Rgb(255, 196, 61);
    pub const TEMP_COOL: Color = Color::Rgb(96, 165, 250);
    pub const PRECIP_BLUE: Color = Color::Rgb(59, 130, 246);

    pub const STATUS_OK: Color = Color::Rgb(52, 211, 153);
    pub const STATUS_WARN: Color = Color::Rgb(251, 191, 36);
    pub const STATUS_ERR: Color = Color::Rgb(251, 113, 133);
}

/// Builds a consistent rounded dark-navy bordered panel.
#[must_use]
pub fn panel_block(title: &str, border_color: Color, bg_color: Color, ascii: bool) -> Block<'_> {
    let border_type = if ascii {
        BorderType::Plain
    } else {
        BorderType::Rounded
    };

    Block::default()
        .borders(Borders::ALL)
        .border_type(border_type)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(bg_color).fg(Theme::TEXT_PRIMARY))
        .title(Span::styled(
            title.to_string(),
            Style::default()
                .fg(Theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ))
}

/// Returns an animated spinner glyph for loading states.
#[must_use]
pub fn spinner_glyph(index: usize, ascii: bool) -> &'static str {
    if ascii {
        const FRAMES: [&str; 4] = ["|", "/", "-", "\\"];
        FRAMES[index % FRAMES.len()]
    } else {
        const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        FRAMES[index % FRAMES.len()]
    }
}

/// Chooses a visual accent color for weather icons and hero artwork.
#[must_use]
pub fn category_color(category: WeatherCategory, is_day: bool) -> Color {
    match (category, is_day) {
        (WeatherCategory::Clear, true) => Theme::TEMP_WARM,
        (WeatherCategory::Clear, false) => Theme::ACCENT_CYAN,
        (WeatherCategory::PartlyCloudy, _) => Theme::ACCENT_BLUE,
        (WeatherCategory::Cloudy | WeatherCategory::Fog, _) => Theme::TEXT_SECONDARY,
        (WeatherCategory::Drizzle | WeatherCategory::Rain, _) => Theme::PRECIP_BLUE,
        (WeatherCategory::Snow, _) => Theme::TEXT_PRIMARY,
        (WeatherCategory::Thunderstorm, _) => Theme::STATUS_WARN,
        (WeatherCategory::Unknown, _) => Theme::ACCENT_CYAN,
    }
}

/// Draws the entire Rust Weather CLI dashboard into the current terminal frame.
pub fn render(frame: &mut Frame, app: &App) {
    let full_area = frame.area();

    // Paint the entire terminal background deep navy so rounded corners look seamless.
    frame.render_widget(
        Block::default().style(Style::default().bg(Theme::BG_CANVAS)),
        full_area,
    );

    let areas = layout::compute_layout(full_area);
    if areas.too_small {
        render_too_small_notice(frame, full_area, app);
        return;
    }

    header::render(frame, areas.header, app);
    search::render(frame, areas.search, app);
    current_weather::render(frame, areas.current_weather, app);
    forecast::render(frame, areas.forecast, app);
    footer::render(frame, areas.footer, app);
}

fn render_too_small_notice(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    let block = panel_block(
        " Rust Weather CLI ",
        Theme::BORDER_CYAN,
        Theme::BG_PANEL,
        app.ascii_icons,
    );
    let msg = vec![
        Line::from(Span::styled(
            "Terminal window is too small.",
            Style::default()
                .fg(Theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("Current: {}x{}  •  Minimum: 48x22", area.width, area.height),
            Style::default().fg(Theme::TEXT_SECONDARY),
        )),
        Line::from(Span::styled(
            "Resize the terminal or press Q / Esc to exit.",
            Style::default().fg(Theme::TEXT_MUTED),
        )),
    ];
    let paragraph = Paragraph::new(msg)
        .block(block)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    frame.render_widget(paragraph, area);
}
