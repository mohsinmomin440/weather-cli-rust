//! Footer panel displaying keyboard shortcuts, API attribution, and app status.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, AppStatus, InputMode};
use crate::config::{API_WEBSITE, DEVELOPER_NAME};
use crate::ui::{Theme, panel_block};
use crate::utils::formatting::format_countdown;

/// Renders keyboard shortcuts, developer/API attribution, and connection status.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel_block("", Theme::BORDER_MUTED, Theme::BG_PANEL, app.ascii_icons);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let shortcuts = match app.input_mode {
        InputMode::Editing => Line::from(vec![
            key_badge("Enter"),
            desc_span(" Search  "),
            key_badge("Up/Down"),
            desc_span(" History  "),
            key_badge("Esc"),
            desc_span(" Cancel/Exit  "),
            key_badge("Tab"),
            desc_span(" Nav  "),
            key_badge("Ctrl+C"),
            desc_span(" Quit"),
        ]),
        InputMode::Normal => Line::from(vec![
            key_badge("/"),
            desc_span(" Search  "),
            key_badge("R"),
            desc_span(" Refresh  "),
            key_badge("<-/->"),
            desc_span(" Day  "),
            key_badge("U"),
            desc_span(" C/F  "),
            key_badge("A"),
            desc_span(" Icons  "),
            key_badge("Q/Esc"),
            desc_span(" Exit"),
        ]),
    };

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(inner);

    frame.render_widget(Paragraph::new(shortcuts), rows[0]);

    let bottom_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
        .split(rows[1]);

    let attribution = Line::from(vec![
        Span::styled(
            format!(" {DEVELOPER_NAME} "),
            Style::default()
                .fg(Theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("• ", Style::default().fg(Theme::TEXT_MUTED)),
        Span::styled(
            format!("Open-Meteo API ({API_WEBSITE})"),
            Style::default().fg(Theme::ACCENT_BLUE),
        ),
    ]);

    let (status_label, status_color) = match &app.status {
        AppStatus::Loading(_) => ("Syncing...", Theme::ACCENT_CYAN),
        AppStatus::Ready(_) => ("Online", Theme::STATUS_OK),
        AppStatus::Error(_) => ("Attention", Theme::STATUS_ERR),
        AppStatus::Idle(_) => ("Standby", Theme::TEXT_SECONDARY),
    };

    let mode_text = match app.input_mode {
        InputMode::Editing => "SEARCH",
        InputMode::Normal => "NAV",
    };

    let icon_mode = if app.ascii_icons { "ASCII" } else { "UNICODE" };
    let unit_text = app.temperature_unit.label(app.ascii_icons);
    let sync_text = match app.auto_refresh_remaining_secs() {
        Some(secs) => format!(" • Sync {}", format_countdown(secs)),
        None => String::new(),
    };

    let status_line = Line::from(vec![
        Span::styled(
            format!("[{mode_text} | {unit_text} | {icon_mode}{sync_text}] "),
            Style::default().fg(Theme::TEXT_MUTED),
        ),
        Span::styled("Status: ", Style::default().fg(Theme::TEXT_SECONDARY)),
        Span::styled(
            format!("{status_label} "),
            Style::default()
                .fg(status_color)
                .add_modifier(Modifier::BOLD),
        ),
    ]);

    frame.render_widget(Paragraph::new(attribution), bottom_cols[0]);
    frame.render_widget(
        Paragraph::new(status_line).alignment(Alignment::Right),
        bottom_cols[1],
    );
}

fn key_badge(key: &str) -> Span<'_> {
    Span::styled(
        format!(" [{key}]"),
        Style::default()
            .fg(Theme::ACCENT_CYAN)
            .add_modifier(Modifier::BOLD),
    )
}

fn desc_span(text: &str) -> Span<'_> {
    Span::styled(text, Style::default().fg(Theme::TEXT_SECONDARY))
}
