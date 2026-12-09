//! Interactive City Search panel with validation, scrolling, history, and spinner.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, AppStatus, InputMode};
use crate::ui::{Theme, panel_block, spinner_glyph};

/// Computes the horizontally scrolled text window and relative cursor offset
/// so long city queries remain editable on narrow terminals.
#[must_use]
pub fn visible_search_window(input: &str, cursor_pos: usize, max_cols: usize) -> (String, usize) {
    let chars: Vec<char> = input.chars().collect();
    let clamped_cursor = cursor_pos.min(chars.len());
    if max_cols == 0 {
        return (String::new(), 0);
    }
    if chars.len() < max_cols {
        return (input.to_string(), clamped_cursor);
    }

    let window_len = max_cols.saturating_sub(1).max(1);
    let mut start = clamped_cursor.saturating_sub(window_len);
    if start + window_len > chars.len() {
        start = chars.len().saturating_sub(window_len);
    }
    let end = (start + window_len).min(chars.len());
    let visible: String = chars[start..end].iter().collect();
    let rel_cursor = clamped_cursor.saturating_sub(start);
    (visible, rel_cursor)
}

/// Renders the City Search bar and validation/loading feedback line.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let is_editing = app.input_mode == InputMode::Editing;
    let border_color = if is_editing {
        Theme::BORDER_CYAN
    } else {
        Theme::BORDER_MUTED
    };

    let mode_tag = if is_editing {
        if app.recent_cities.is_empty() {
            " Search City [EDITING] "
        } else {
            " Search City [EDITING • Up/Down History] "
        }
    } else {
        " Search City [Press / to type] "
    };

    let block = panel_block(mode_tag, border_color, Theme::BG_PANEL, app.ascii_icons);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(inner);

    let show_hint = rows[0].width >= 76;
    let (input_area, hint_area) = if show_hint {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(20), Constraint::Length(24)])
            .split(rows[0]);
        (cols[0], Some(cols[1]))
    } else {
        (rows[0], None)
    };

    let prompt_arrow = if app.ascii_icons { ">" } else { "▸" };
    let prefix = format!(" {prompt_arrow} City: ");
    let prefix_chars = prefix.chars().count();
    let available_input_cols = usize::from(input_area.width).saturating_sub(prefix_chars);

    let (display_text, rel_cursor) =
        visible_search_window(&app.search_input, app.cursor_position, available_input_cols);

    let input_span = if app.search_input.is_empty() {
        Span::styled(
            "Type a city (e.g. Keshod, Ahmedabad, Tokyo)...",
            Style::default().fg(Theme::TEXT_MUTED),
        )
    } else {
        Span::styled(
            display_text,
            Style::default()
                .fg(Theme::TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )
    };

    let line1 = Line::from(vec![
        Span::styled(
            prefix,
            Style::default()
                .fg(Theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ),
        input_span,
    ]);

    frame.render_widget(Paragraph::new(line1), input_area);

    if let Some(hint_rect) = hint_area {
        let hint_text = if is_editing {
            "[Enter] Search  [Tab] Nav "
        } else {
            "[Enter] Search  [R] Sync  "
        };
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                hint_text,
                Style::default().fg(Theme::TEXT_MUTED),
            )))
            .alignment(Alignment::Right),
            hint_rect,
        );
    }

    let line2 = match &app.status {
        AppStatus::Loading(msg) => {
            let spin = spinner_glyph(app.spinner_index, app.ascii_icons);
            Line::from(vec![
                Span::styled(
                    format!(" {spin} "),
                    Style::default()
                        .fg(Theme::ACCENT_CYAN)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(msg.clone(), Style::default().fg(Theme::ACCENT_BLUE)),
            ])
        }
        AppStatus::Error(msg) => {
            let icon = if app.ascii_icons { "[!]" } else { "✖" };
            Line::from(vec![
                Span::styled(
                    format!(" {icon} "),
                    Style::default()
                        .fg(Theme::STATUS_ERR)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(msg.clone(), Style::default().fg(Theme::STATUS_ERR)),
            ])
        }
        AppStatus::Ready(msg) => {
            let dot = if app.ascii_icons { "*" } else { "●" };
            Line::from(vec![
                Span::styled(
                    format!(" {dot} "),
                    Style::default()
                        .fg(Theme::STATUS_OK)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(msg.clone(), Style::default().fg(Theme::TEXT_SECONDARY)),
            ])
        }
        AppStatus::Idle(msg) => {
            let dot = if app.ascii_icons { "-" } else { "○" };
            Line::from(vec![
                Span::styled(format!(" {dot} "), Style::default().fg(Theme::ACCENT_BLUE)),
                Span::styled(msg.clone(), Style::default().fg(Theme::TEXT_SECONDARY)),
            ])
        }
    };

    frame.render_widget(Paragraph::new(line2), rows[1]);

    if is_editing && !app.is_loading && input_area.height > 0 && input_area.width > 2 {
        let cursor_x = input_area
            .x
            .saturating_add((prefix_chars + rel_cursor) as u16)
            .min(input_area.x + input_area.width.saturating_sub(1));
        frame.set_cursor_position(Position::new(cursor_x, input_area.y));
    }
}
