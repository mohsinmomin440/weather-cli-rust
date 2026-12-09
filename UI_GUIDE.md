# Terminal UI Design & Controls Guide

> **Powered by Mohsinali Momin** | Ratatui & Crossterm Dashboard Reference

This document describes the visual styling, responsive layout behavior, keyboard controls, and Windows terminal compatibility of **Rust Weather CLI**.

---

## 1. Color Palette (`Theme` in `src/ui/mod.rs`)

| Token | RGB Value | Role |
| :--- | :--- | :--- |
| `BG_CANVAS` | `Rgb(8, 13, 28)` | Deep dark-navy background painted across the entire terminal |
| `BG_PANEL` | `Rgb(13, 22, 44)` | Main section panels (`Header`, `Search`, `Current Weather`, `Forecast`, `Footer`) |
| `BG_CARD` | `Rgb(18, 31, 60)` | Inner Hero, Details, and Forecast cards |
| `BG_CARD_ACTIVE` | `Rgb(24, 46, 86)` | Highlighted background for the selected day card |
| `BORDER_CYAN` | `Rgb(0, 229, 255)` | Neon cyan border for Header, active Search box, and selected card |
| `BORDER_BLUE` | `Rgb(56, 189, 248)` | Neon sky-blue accent border for Weather and Forecast containers |
| `BORDER_MUTED` | `Rgb(38, 66, 118)` | Soft cobalt border for secondary cards and inactive panels |
| `TEXT_PRIMARY` | `Rgb(236, 244, 255)` | Crisp ice-white headings and primary temperatures |
| `TEXT_SECONDARY` | `Rgb(142, 169, 212)` | Cool steel labels, timestamps, and subtitles |
| `TEMP_WARM` | `Rgb(255, 196, 61)` | Warm amber gold for daytime sun and daily max (`▲`) temperatures |
| `TEMP_COOL` | `Rgb(96, 165, 250)` | Cool blue for daily min (`▼`) temperatures |
| `PRECIP_BLUE` | `Rgb(59, 130, 246)` | Cerulean blue for precipitation and rain probability |
| `STATUS_OK` / `WARN` / `ERR` | Mint / Amber / Coral | Ready indicator (`●`), storm highlights, and error banners (`✖`) |

---

## 2. Dashboard Regions & Responsive Behavior (`src/ui/layout.rs`)

```text
+-------------------------------------------------------------------+
| Header (4 rows): Icon + Title + Tagline | Powered by Mohsinali    |
|                  Active Location        | Live Local Date & Time  |
+-------------------------------------------------------------------+
| Search City (4 rows): > City: [input]                             |
|                       Spinner / Ready / Validation Error Banner   |
+-------------------------------------------------------------------+
| Current Weather (Min 10 rows):                                    |
|   +-----------------------+ +-----------------------------------+ |
|   | Hero Weather Art      | | City, Country & Coordinates       | |
|   | Big Temp (C & F)      | | Feels Like, Humidity + Gauge Bar, | |
|   | Condition + Day/Night | | Wind, Precipitation, Updated Time | |
|   +-----------------------+ +-----------------------------------+ |
+-------------------------------------------------------------------+
| 5-Day Forecast (9–11 rows):                                       |
|   [ Day 1 ]   [ Day 2 ]   [ Day 3 ]   [ Day 4 ]   [ Day 5 ]       |
+-------------------------------------------------------------------+
| Footer (4 rows): Mode-aware Keyboard Shortcuts                    |
|                  Mohsinali Momin • Open-Meteo | [MODE] Status     |
+-------------------------------------------------------------------+
```

### Responsive Breakpoints
- **Full Dashboard (`width >= 75`, `height >= 26`)**: Side-by-side Hero + Details in Current Weather and 5 horizontal Forecast cards.
- **Narrow Width (`48 <= width < 75`)**: Stacks Current Weather Hero over Details vertically and renders compact single-row Forecast entries so nothing clips.
- **Tiny Terminal (`width < 48` or `height < 22`)**: Displays a safe resize notice instead of panicking or truncating widgets.

---

## 3. Keyboard Controls & Modes (`src/app.rs`)

To allow typing cities containing `q` or `r` (such as **Qatar**, **Rajkot**, or **Paris**) without accidentally triggering exit or refresh, the UI uses two explicit modes shown in the Search title and Footer:

### Search / Editing Mode (`[EDITING]` / `[SEARCH]`)
*Active automatically on startup when running `cargo run` without `--city`.*

| Key | Action |
| :--- | :--- |
| `A–Z`, `Space`, `-`, `.`, `,`, `'` | Type characters into the City Search field (scrolls horizontally on narrow screens) |
| `↑` / `↓` | Cycle through recent searched cities (preserving any unsent draft) |
| `←` / `→` / `Home` / `End` | Move text cursor inside the City Search box |
| `Backspace` / `Delete` | Remove characters from the input |
| `Enter` | Validate city name, fetch live weather, and switch to `[NAV]` mode |
| `Tab` | Switch to `[NAV]` mode without searching |
| `Esc` | Cancel search back to `[NAV]` (or exit immediately if no weather is loaded) |
| `Ctrl+C` | Exit application immediately |

### Dashboard Navigation Mode (`[NAV]`)
*Active automatically when launching with `--city` or after pressing `Enter` on a valid city.*

| Key | Action |
| :--- | :--- |
| `/` or `S` or `Tab` | Focus the City Search bar (`[EDITING]` mode) |
| `Enter` | Focus Search bar (if empty) or run search on current text |
| `R` or `F5` | Refresh live weather immediately (resets the 10-minute auto-sync timer) |
| `←` / `→` | Select between the 5 daily forecast cards (updates wind, UV, and sun times in title) |
| `U` | Toggle temperature unit between Celsius (`°C`) and Fahrenheit (`°F`) |
| `A` | Toggle between Unicode symbols/rounded borders and ASCII fallback |
| `Q` or `Esc` or `Ctrl+C` | Exit cleanly and restore terminal |

---

## 4. Windows 10/11 Compatibility Notes

- **Windows Terminal & PowerShell 7**: Full 24-bit RGB colors and Unicode icons work immediately out of the box.
- **Legacy PowerShell 5.1 (`conhost.exe`)**:
  - Run `chcp 65001` before launching if Unicode glyphs appear as boxes, OR
  - Pass `--ascii` (`cargo run -- --city Keshod --ascii`) or press `A` inside the app.
- **Double Keypress Prevention**: On Windows, Crossterm emits both `Press` and `Release` events for each physical keystroke. `src/main.rs` explicitly ignores `KeyEventKind::Release` so every typed letter and shortcut triggers exactly once.
