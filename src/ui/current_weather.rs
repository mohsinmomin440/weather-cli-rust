//! Current Weather panel displaying hero artwork, large temperature, and metrics.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use crate::app::App;
use crate::config::TemperatureUnit;
use crate::models::WeatherReport;
use crate::ui::layout::compute_current_weather_columns;
use crate::ui::{Theme, category_color, panel_block, spinner_glyph};
use crate::utils::formatting::{
    format_coordinates, format_humidity, format_precipitation, format_sun_time,
    format_temperature_with_unit, format_uv_index, format_wind_with_direction,
};
use crate::utils::weather_codes::{interpret_weather_code, weather_art, weather_icon};

/// Renders the Current Weather section (welcome screen or live city metrics).
pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let outer = panel_block(
        " Current Weather ",
        Theme::BORDER_BLUE,
        Theme::BG_PANEL,
        app.ascii_icons,
    );
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    match &app.weather {
        Some(report) => {
            render_weather_report(frame, inner, report, app.temperature_unit, app.ascii_icons)
        }
        None => render_empty_state(frame, inner, app),
    }
}

fn render_empty_state(frame: &mut Frame, inner: Rect, app: &App) {
    let mut lines = Vec::new();
    lines.push(Line::from(""));

    if app.is_loading {
        let spin = spinner_glyph(app.spinner_index, app.ascii_icons);
        lines.push(Line::from(Span::styled(
            format!("{spin}  Connecting to Open-Meteo..."),
            Style::default()
                .fg(Theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Resolving coordinates and retrieving live weather metrics.",
            Style::default().fg(Theme::TEXT_SECONDARY),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            "Welcome to Rust Weather CLI",
            Style::default()
                .fg(Theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Type any city name in the Search box above and press Enter.",
            Style::default().fg(Theme::TEXT_PRIMARY),
        )));
        lines.push(Line::from(Span::styled(
            "Examples: Keshod  •  Ahmedabad  •  Mumbai  •  London  •  Tokyo",
            Style::default().fg(Theme::ACCENT_BLUE),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Live temperatures, humidity, wind, UV & 5-day forecasts via Open-Meteo.",
            Style::default().fg(Theme::TEXT_MUTED),
        )));
    }

    let widget = Paragraph::new(lines)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    frame.render_widget(widget, inner);
}

fn render_weather_report(
    frame: &mut Frame,
    inner: Rect,
    report: &WeatherReport,
    unit: TemperatureUnit,
    ascii: bool,
) {
    let (hero_area, details_area, stacked) = compute_current_weather_columns(inner);
    let info = interpret_weather_code(report.current.weather_code);
    let accent = category_color(info.category, report.current.is_day);
    let icon = weather_icon(info.category, report.current.is_day, ascii);

    // Left Hero Card: ASCII/Unicode Art + Big Temperature + Condition
    let hero_block = panel_block("", Theme::BORDER_MUTED, Theme::BG_CARD, ascii);
    let hero_inner = hero_block.inner(hero_area);
    frame.render_widget(hero_block, hero_area);

    let primary_temp = format_temperature_with_unit(report.current.temperature_c, unit, ascii);
    let secondary_temp =
        format_temperature_with_unit(report.current.temperature_c, unit.toggled(), ascii);
    let day_phase = if report.current.is_day {
        "Daytime"
    } else {
        "Nighttime"
    };

    let mut hero_lines = Vec::new();
    if !stacked && hero_inner.height >= 7 {
        for art_line in weather_art(info.category, report.current.is_day, ascii) {
            hero_lines.push(Line::from(Span::styled(
                art_line,
                Style::default().fg(accent).add_modifier(Modifier::BOLD),
            )));
        }
    }
    hero_lines.push(Line::from(vec![
        Span::styled(
            format!("{primary_temp} "),
            Style::default()
                .fg(Theme::TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("({secondary_temp})"),
            Style::default().fg(Theme::TEXT_SECONDARY),
        ),
    ]));
    hero_lines.push(Line::from(vec![
        Span::styled(format!("{icon} "), Style::default().fg(accent)),
        Span::styled(
            info.description,
            Style::default()
                .fg(Theme::ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    if hero_inner.height >= 8
        || (stacked && hero_inner.height >= 3)
        || (!stacked && hero_inner.height < 7)
    {
        hero_lines.push(Line::from(Span::styled(
            format!("{day_phase}  •  WMO {}", info.code),
            Style::default().fg(Theme::TEXT_MUTED),
        )));
    }

    frame.render_widget(
        Paragraph::new(hero_lines).alignment(Alignment::Center),
        hero_inner,
    );

    // Right Details Card: City, Country, Coords, Feels Like, Humidity, Wind, Precip, Sun/UV
    let details_block = panel_block("", Theme::BORDER_MUTED, Theme::BG_CARD, ascii);
    let details_inner = details_block.inner(details_area);
    frame.render_widget(details_block, details_area);

    let pin = if ascii { "@" } else { "◈" };
    let coords = format_coordinates(report.location.latitude, report.location.longitude, ascii);
    let region_prefix = match &report.location.region {
        Some(region) => format!("{region} • "),
        None => String::new(),
    };

    let feels_like =
        format_temperature_with_unit(report.current.apparent_temperature_c, unit, ascii);
    let humidity = format_humidity(report.current.humidity_percent);
    let humidity_bar = build_humidity_gauge(report.current.humidity_percent, ascii);
    let wind = format_wind_with_direction(
        report.current.wind_speed_kmh,
        report.current.wind_direction_deg,
    );
    let precip = format_precipitation(report.current.precipitation_mm);
    let updated_at = report.fetched_at.format("%H:%M:%S").to_string();

    let mut detail_lines = vec![
        Line::from(vec![
            Span::styled(
                format!(" {pin} "),
                Style::default()
                    .fg(Theme::ACCENT_CYAN)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                report.location.display_name(),
                Style::default()
                    .fg(Theme::TEXT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(Span::styled(
            format!("   {region_prefix}{coords} ({})", report.timezone_label),
            Style::default().fg(Theme::TEXT_SECONDARY),
        )),
    ];

    if details_inner.height >= 9 {
        detail_lines.push(Line::from(""));
    }

    detail_lines.push(metric_line(
        "Feels Like   ",
        &feels_like,
        Theme::TEMP_WARM,
        None,
    ));
    detail_lines.push(metric_line(
        "Humidity     ",
        &humidity,
        Theme::ACCENT_CYAN,
        Some((humidity_bar, Theme::BORDER_BLUE)),
    ));
    detail_lines.push(metric_line(
        "Wind Speed   ",
        &wind,
        Theme::ACCENT_BLUE,
        None,
    ));
    detail_lines.push(metric_line(
        "Precipitation",
        &precip,
        Theme::PRECIP_BLUE,
        None,
    ));

    if details_inner.height >= 8
        && let Some(today) = report.forecast.first()
    {
        let sunrise = format_sun_time(today.sunrise.as_deref());
        let sunset = format_sun_time(today.sunset.as_deref());
        let uv = format_uv_index(today.uv_index_max);
        detail_lines.push(metric_line(
            "Sun & UV     ",
            &format!("{sunrise} - {sunset}"),
            Theme::TEMP_WARM,
            Some((format!("  •  UV {uv}"), Theme::TEXT_SECONDARY)),
        ));
    }

    if details_inner.height >= 7 {
        detail_lines.push(metric_line(
            "Condition    ",
            info.description,
            accent,
            Some((format!("  (Updated {updated_at})"), Theme::TEXT_MUTED)),
        ));
    }

    frame.render_widget(
        Paragraph::new(detail_lines).wrap(Wrap { trim: false }),
        details_inner,
    );
}

fn metric_line<'a>(
    label: &'a str,
    value: &str,
    value_color: ratatui::style::Color,
    extra: Option<(String, ratatui::style::Color)>,
) -> Line<'a> {
    let mut spans = vec![
        Span::styled(
            format!("   {label} : "),
            Style::default().fg(Theme::TEXT_SECONDARY),
        ),
        Span::styled(
            value.to_string(),
            Style::default()
                .fg(value_color)
                .add_modifier(Modifier::BOLD),
        ),
    ];
    if let Some((suffix, color)) = extra {
        spans.push(Span::styled(suffix, Style::default().fg(color)));
    }
    Line::from(spans)
}

fn build_humidity_gauge(percent: u8, ascii: bool) -> String {
    let total_slots = 10usize;
    let filled = (usize::from(percent.min(100)) * total_slots + 50) / 100;
    let (fill_ch, empty_ch) = if ascii { ('#', '-') } else { ('█', '░') };
    let bar: String = (0..total_slots)
        .map(|i| if i < filled { fill_ch } else { empty_ch })
        .collect();
    format!("  [{bar}]")
}
