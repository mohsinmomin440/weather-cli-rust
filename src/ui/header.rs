//! Header panel displaying app title, weather icon, live clock, and attribution.

use chrono::Local;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::config::{APP_NAME, APP_TAGLINE, POWERED_BY_LABEL};
use crate::ui::{Theme, category_color, panel_block};
use crate::utils::weather_codes::{WeatherCategory, interpret_weather_code, weather_icon};

/// Renders the dashboard header bar.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel_block("", Theme::BORDER_CYAN, Theme::BG_PANEL, app.ascii_icons);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let (header_icon, icon_color, location_subtitle) = match &app.weather {
        Some(report) => {
            let info = interpret_weather_code(report.current.weather_code);
            let icon = weather_icon(info.category, report.current.is_day, app.ascii_icons);
            let color = category_color(info.category, report.current.is_day);
            (
                icon,
                color,
                format!("Active: {}", report.location.display_name()),
            )
        }
        None => (
            weather_icon(WeatherCategory::Clear, true, app.ascii_icons),
            Theme::TEMP_WARM,
            "Interactive Terminal Weather Dashboard".to_string(),
        ),
    };

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(inner);

    let left_lines = vec![
        Line::from(vec![
            Span::styled(
                format!(" {header_icon} "),
                Style::default().fg(icon_color).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                APP_NAME.to_uppercase(),
                Style::default()
                    .fg(Theme::ACCENT_CYAN)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("  │  ", Style::default().fg(Theme::BORDER_MUTED)),
            Span::styled(APP_TAGLINE, Style::default().fg(Theme::TEXT_PRIMARY)),
        ]),
        Line::from(vec![
            Span::styled("   ", Style::default()),
            Span::styled(
                location_subtitle,
                Style::default().fg(Theme::TEXT_SECONDARY),
            ),
        ]),
    ];

    let now_str = Local::now().format("%a, %d %b %Y  %H:%M:%S").to_string();
    let badge_prefix = if app.ascii_icons { "*" } else { "⚡" };
    let right_lines = vec![
        Line::from(vec![Span::styled(
            format!("{badge_prefix} {POWERED_BY_LABEL} "),
            Style::default()
                .fg(Theme::ACCENT_BLUE)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            format!("{now_str} "),
            Style::default().fg(Theme::TEXT_SECONDARY),
        )]),
    ];

    frame.render_widget(Paragraph::new(left_lines), cols[0]);
    frame.render_widget(
        Paragraph::new(right_lines).alignment(Alignment::Right),
        cols[1],
    );
}
