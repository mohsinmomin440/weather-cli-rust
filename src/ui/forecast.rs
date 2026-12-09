//! Five-Day Forecast panel displaying five responsive daily forecast cards.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::config::TemperatureUnit;
use crate::models::DailyForecast;
use crate::ui::layout::compute_forecast_cards;
use crate::ui::{Theme, category_color, panel_block};
use crate::utils::formatting::{
    format_forecast_date, format_rain_probability, format_short_weekday, format_sun_time,
    format_temperature_with_unit, format_uv_index, format_wind_speed,
};
use crate::utils::weather_codes::{interpret_weather_code, weather_icon};

/// Renders the 5-Day Forecast container and individual forecast cards.
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let title = match &app.weather {
        Some(report) if !report.forecast.is_empty() => {
            let idx = app.selected_day.min(report.forecast.len() - 1);
            let day = &report.forecast[idx];
            let weekday = format_short_weekday(&day.date);
            let wind = format_wind_speed(day.wind_speed_max_kmh);
            let uv = format_uv_index(day.uv_index_max);
            let sunrise = format_sun_time(day.sunrise.as_deref());
            let sunset = format_sun_time(day.sunset.as_deref());

            if area.width >= 90 && day.sunrise.is_some() {
                format!(
                    " 5-Day Forecast  •  {weekday}: Wind {wind}  •  UV {uv}  •  Sun {sunrise}-{sunset} "
                )
            } else {
                format!(" 5-Day Forecast  •  {weekday} Peak Wind: {wind} ")
            }
        }
        _ => " 5-Day Forecast ".to_string(),
    };

    let block = panel_block(&title, Theme::BORDER_BLUE, Theme::BG_PANEL, app.ascii_icons);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(report) = &app.weather else {
        let placeholder = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "5-day forecast cards will appear here once a city is loaded.",
                Style::default().fg(Theme::TEXT_MUTED),
            )),
        ])
        .alignment(Alignment::Center);
        frame.render_widget(placeholder, inner);
        return;
    };

    if report.forecast.is_empty() {
        return;
    }

    let (cards, compact_vertical) = compute_forecast_cards(inner, report.forecast.len());
    for (idx, (card_rect, day)) in cards.iter().zip(report.forecast.iter()).enumerate() {
        let is_selected = idx == app.selected_day;
        if compact_vertical {
            render_compact_row(
                frame,
                *card_rect,
                day,
                is_selected,
                app.temperature_unit,
                app.ascii_icons,
            );
        } else {
            render_card(
                frame,
                *card_rect,
                day,
                is_selected,
                app.temperature_unit,
                app.ascii_icons,
            );
        }
    }
}

fn render_card(
    frame: &mut Frame,
    area: Rect,
    day: &DailyForecast,
    is_selected: bool,
    unit: TemperatureUnit,
    ascii: bool,
) {
    let (border_color, bg_color) = if is_selected {
        (Theme::BORDER_CYAN, Theme::BG_CARD_ACTIVE)
    } else {
        (Theme::BORDER_MUTED, Theme::BG_CARD)
    };

    let card_block = panel_block("", border_color, bg_color, ascii);
    let inner = card_block.inner(area);
    frame.render_widget(card_block, area);

    let info = interpret_weather_code(day.weather_code);
    let icon = weather_icon(info.category, true, ascii);
    let icon_color = category_color(info.category, true);

    let date_label = format_forecast_date(&day.date);
    let max_temp = format_temperature_with_unit(day.temp_max_c, unit, ascii);
    let min_temp = format_temperature_with_unit(day.temp_min_c, unit, ascii);
    let rain_prob = format_rain_probability(day.precipitation_probability);

    let (hi_sym, lo_sym, drop_sym) = if ascii {
        ("H", "L", "Rain:")
    } else {
        ("▲", "▼", "☂")
    };

    let date_style = if is_selected {
        Style::default()
            .fg(Theme::ACCENT_CYAN)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(Theme::TEXT_PRIMARY)
            .add_modifier(Modifier::BOLD)
    };

    let mut lines = vec![
        Line::from(Span::styled(date_label, date_style)),
        Line::from(Span::styled(
            icon,
            Style::default().fg(icon_color).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            info.short_label,
            Style::default().fg(Theme::TEXT_SECONDARY),
        )),
        Line::from(Span::styled(
            format!("{hi_sym} {max_temp}"),
            Style::default()
                .fg(Theme::TEMP_WARM)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("{lo_sym} {min_temp}"),
            Style::default().fg(Theme::TEMP_COOL),
        )),
        Line::from(Span::styled(
            format!("{drop_sym} {rain_prob}"),
            Style::default().fg(Theme::PRECIP_BLUE),
        )),
    ];

    // Show wind speed inside the card if vertical terminal space allows.
    if inner.height >= 7 {
        let wind_label = format_wind_speed(day.wind_speed_max_kmh);
        lines.push(Line::from(Span::styled(
            wind_label,
            Style::default().fg(Theme::TEXT_MUTED),
        )));
    }

    frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), inner);
}

fn render_compact_row(
    frame: &mut Frame,
    area: Rect,
    day: &DailyForecast,
    is_selected: bool,
    unit: TemperatureUnit,
    ascii: bool,
) {
    let info = interpret_weather_code(day.weather_code);
    let icon = weather_icon(info.category, true, ascii);
    let date_label = format_forecast_date(&day.date);
    let max_t = format_temperature_with_unit(day.temp_max_c, unit, ascii);
    let min_t = format_temperature_with_unit(day.temp_min_c, unit, ascii);
    let rain = format_rain_probability(day.precipitation_probability);

    let bg = if is_selected {
        Theme::BG_CARD_ACTIVE
    } else {
        Theme::BG_PANEL
    };

    let line = Line::from(vec![
        Span::styled(
            if is_selected { " > " } else { "   " },
            Style::default().fg(Theme::ACCENT_CYAN),
        ),
        Span::styled(
            format!("{date_label:<11} "),
            Style::default().fg(Theme::TEXT_PRIMARY),
        ),
        Span::styled(
            format!("{icon} "),
            Style::default().fg(category_color(info.category, true)),
        ),
        Span::styled(format!("{max_t} "), Style::default().fg(Theme::TEMP_WARM)),
        Span::styled(format!("/ {min_t} "), Style::default().fg(Theme::TEMP_COOL)),
        Span::styled(
            format!("Rain {rain}"),
            Style::default().fg(Theme::PRECIP_BLUE),
        ),
    ])
    .style(Style::default().bg(bg));

    frame.render_widget(Paragraph::new(line), area);
}
