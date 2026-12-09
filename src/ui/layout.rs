//! Responsive terminal layout computation for the dashboard panels.

use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// Computed screen regions for the five main dashboard sections.
#[derive(Debug, Clone, Copy)]
pub struct DashboardLayout {
    pub header: Rect,
    pub search: Rect,
    pub current_weather: Rect,
    pub forecast: Rect,
    pub footer: Rect,
    pub too_small: bool,
}

/// Splits the available terminal `area` into Header, Search, Current Weather,
/// 5-Day Forecast, and Footer regions.
#[must_use]
pub fn compute_layout(area: Rect) -> DashboardLayout {
    if area.width < 48 || area.height < 22 {
        return DashboardLayout {
            header: area,
            search: Rect::default(),
            current_weather: Rect::default(),
            forecast: Rect::default(),
            footer: Rect::default(),
            too_small: true,
        };
    }

    let forecast_height = if area.height >= 34 {
        11
    } else if area.height >= 26 && area.width >= 75 {
        10
    } else if area.width < 75 {
        7
    } else {
        9
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .horizontal_margin(1)
        .vertical_margin(0)
        .constraints([
            Constraint::Length(4),               // Header
            Constraint::Length(4),               // City Search
            Constraint::Min(10),                 // Current Weather (at least 6 inner lines)
            Constraint::Length(forecast_height), // 5-Day Forecast
            Constraint::Length(4),               // Footer
        ])
        .split(area);

    DashboardLayout {
        header: chunks[0],
        search: chunks[1],
        current_weather: chunks[2],
        forecast: chunks[3],
        footer: chunks[4],
        too_small: false,
    }
}

/// Splits the Current Weather inner panel into Hero and Details sub-panels.
///
/// Switches from side-by-side columns to stacked rows on narrow terminals.
#[must_use]
pub fn compute_current_weather_columns(inner: Rect) -> (Rect, Rect, bool) {
    if inner.width >= 72 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(inner);
        (cols[0], cols[1], false)
    } else {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
            .split(inner);
        (rows[0], rows[1], true)
    }
}

/// Computes `count` forecast card rectangles (side-by-side on normal screens,
/// stacked vertically when width is very narrow).
#[must_use]
pub fn compute_forecast_cards(inner: Rect, count: usize) -> (Vec<Rect>, bool) {
    if count == 0 {
        return (Vec::new(), false);
    }

    if inner.width >= 75 {
        let constraints = vec![Constraint::Ratio(1, count as u32); count];
        let rects = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(constraints)
            .split(inner);
        (rects.to_vec(), false)
    } else {
        let constraints = vec![Constraint::Length(1); count];
        let rects = Layout::default()
            .direction(Direction::Vertical)
            .constraints(constraints)
            .split(inner);
        (rects.to_vec(), true)
    }
}
