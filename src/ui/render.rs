//! Frame rendering for the interactive shell.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Clear, List, ListItem, ListState, Padding, Paragraph, Wrap,
};

use crate::app::{App, Section};
use crate::config::ThemeName;
use crate::ui::theme::Theme;

const MIN_WIDTH: u16 = 60;
const MIN_HEIGHT: u16 = 20;
const SIDEBAR_WIDTH: u16 = 24;
const SIDEBAR_BREAKPOINT: u16 = 78;
const HELP_MAX_WIDTH: u16 = 64;
const HELP_MAX_HEIGHT: u16 = 16;

/// Renders one complete frame of the interactive shell.
pub(crate) fn render(frame: &mut Frame<'_>, app: &App) {
    let area = frame.area();
    let theme = app.theme();

    frame.render_widget(
        Block::default().style(Style::default().bg(theme.background)),
        area,
    );

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        render_too_small(frame, area, theme);
        return;
    }

    let rows = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(8),
        Constraint::Length(5),
    ])
    .spacing(1)
    .split(area);

    render_header(frame, rows[0], theme);
    render_body(frame, rows[1], app, theme);
    render_footer(frame, rows[2], theme);

    if app.help_visible() {
        render_help(frame, area, theme);
    }
}

fn render_header(frame: &mut Frame<'_>, area: Rect, theme: Theme) {
    let rows = Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(area);
    let columns = Layout::horizontal([Constraint::Min(24), Constraint::Length(22)]).split(rows[0]);

    let brand = Line::from(vec![
        Span::styled(
            " SONORA ",
            Style::default()
                .fg(theme.background)
                .bg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  terminal music", Style::default().fg(theme.muted)),
    ]);
    frame.render_widget(Paragraph::new(brand), columns[0]);

    let metadata = Line::from(vec![
        Span::styled(
            format!("v{}", env!("CARGO_PKG_VERSION")),
            Style::default().fg(theme.muted),
        ),
        Span::styled("  ·  ", Style::default().fg(theme.border)),
        Span::styled("pre-alpha", Style::default().fg(theme.accent_soft)),
    ])
    .alignment(Alignment::Right);
    frame.render_widget(Paragraph::new(metadata), columns[1]);

    frame.render_widget(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(theme.border)),
        rows[1],
    );
}

fn render_body(frame: &mut Frame<'_>, area: Rect, app: &App, theme: Theme) {
    if area.width >= SIDEBAR_BREAKPOINT {
        let columns = Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Min(30)])
            .spacing(1)
            .split(area);

        render_sidebar(frame, columns[0], app, theme);
        render_content(frame, columns[1], app, theme);
    } else {
        render_content(frame, area, app, theme);
    }
}

fn render_sidebar(frame: &mut Frame<'_>, area: Rect, app: &App, theme: Theme) {
    let block = panel_block("NAVIGATE", theme);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let items = Section::ALL
        .iter()
        .map(|section| ListItem::new(section.title()))
        .collect::<Vec<_>>();

    let list = List::new(items)
        .block(Block::default().padding(Padding::new(1, 1, 1, 0)))
        .highlight_style(
            Style::default()
                .fg(theme.accent)
                .bg(theme.surface_alt)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");

    let mut state = ListState::default();
    state.select(Section::ALL.iter().position(|item| *item == app.section()));

    frame.render_stateful_widget(list, inner, &mut state);
}

fn render_content(frame: &mut Frame<'_>, area: Rect, app: &App, theme: Theme) {
    let block = panel_block(&app.section().title().to_uppercase(), theme);
    let inner = block.inner(area).inner(Margin::new(2, 1));
    frame.render_widget(block, area);

    match app.section() {
        Section::NowPlaying => render_empty_state(
            frame,
            inner,
            theme,
            "♫",
            "Nothing playing",
            "Local playback lands next.",
        ),
        Section::Library => render_empty_state(
            frame,
            inner,
            theme,
            "▤",
            "No local library yet",
            "Library scanning lands next.",
        ),
        Section::Queue => render_empty_state(
            frame,
            inner,
            theme,
            "≡",
            "Queue is empty",
            "Tracks will appear here.",
        ),
        Section::Settings => render_settings(frame, inner, app, theme),
    }
}

fn render_empty_state(
    frame: &mut Frame<'_>,
    area: Rect,
    theme: Theme,
    symbol: &str,
    title: &str,
    message: &str,
) {
    let lines = vec![
        Line::from(Span::styled(
            symbol,
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            title,
            Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(message, Style::default().fg(theme.muted))),
    ];

    let rows = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(5),
        Constraint::Fill(1),
    ])
    .split(area);

    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        rows[1],
    );
}

fn render_settings(frame: &mut Frame<'_>, area: Rect, app: &App, theme: Theme) {
    let theme_names = ThemeName::ALL
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" → ");

    let lines = vec![
        Line::from(Span::styled(
            "CONFIGURATION",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("Config file  ", Style::default().fg(theme.muted)),
            Span::styled(
                app.config_path().display().to_string(),
                Style::default().fg(theme.text),
            ),
        ]),
        Line::from(vec![
            Span::styled("Theme        ", Style::default().fg(theme.muted)),
            Span::styled(
                app.theme_name().to_string(),
                Style::default().fg(theme.text),
            ),
        ]),
        Line::from(vec![
            Span::styled("Cycle        ", Style::default().fg(theme.muted)),
            Span::styled(theme_names, Style::default().fg(theme.text)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Press t to cycle themes for this session.",
            Style::default().fg(theme.accent_soft),
        )),
        Line::from(Span::styled(
            "Audio, key-binding, and provider settings arrive with those subsystems.",
            Style::default().fg(theme.muted),
        )),
    ];

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

fn render_footer(frame: &mut Frame<'_>, area: Rect, theme: Theme) {
    let block = panel_block("PLAYBACK", theme);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(inner);

    let columns = Layout::horizontal([Constraint::Min(20), Constraint::Length(13)]).split(rows[0]);

    let now_playing = Line::from(vec![
        Span::styled(" ♪  ", Style::default().fg(theme.accent)),
        Span::styled("No track loaded", Style::default().fg(theme.text)),
    ]);
    frame.render_widget(Paragraph::new(now_playing), columns[0]);

    let time = Line::from(Span::styled(
        "00:00 / 00:00",
        Style::default().fg(theme.muted),
    ))
    .alignment(Alignment::Right);
    frame.render_widget(Paragraph::new(time), columns[1]);

    let progress = format!(" {} ", "─".repeat(rows[1].width.saturating_sub(2) as usize));
    frame.render_widget(
        Paragraph::new(progress).style(Style::default().fg(theme.border)),
        rows[1],
    );

    let mut hints = Vec::new();
    push_hint(&mut hints, "↑↓/jk", "navigate", theme);
    push_hint(&mut hints, "?", "help", theme);
    push_hint(&mut hints, "t", "theme", theme);
    push_hint(&mut hints, "q", "quit", theme);
    frame.render_widget(Paragraph::new(Line::from(hints)), rows[2]);
}

fn push_hint(spans: &mut Vec<Span<'static>>, key: &str, label: &str, theme: Theme) {
    spans.push(Span::styled(
        format!(" {key} "),
        Style::default()
            .fg(theme.accent)
            .bg(theme.surface_alt)
            .add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::styled(
        format!(" {label}  "),
        Style::default().fg(theme.muted),
    ));
}

fn render_help(frame: &mut Frame<'_>, area: Rect, theme: Theme) {
    let width = area.width.saturating_sub(6).min(HELP_MAX_WIDTH);
    let height = area.height.saturating_sub(2).min(HELP_MAX_HEIGHT);
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );

    let block = Block::bordered()
        .title(
            Line::from(" KEYS ")
                .style(Style::default().fg(theme.text).add_modifier(Modifier::BOLD)),
        )
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.surface));

    let inner = block.inner(popup).inner(Margin::new(2, 1));

    frame.render_widget(Clear, popup);
    frame.render_widget(block, popup);

    let keys = [
        ("q / Ctrl+C", "Quit Sonora"),
        ("?", "Toggle this help"),
        ("Esc", "Close this help"),
        ("↑ / k", "Previous section"),
        ("↓ / j", "Next section"),
        ("Tab / Shift+Tab", "Cycle sections"),
        ("t", "Cycle theme"),
    ];

    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        "KEYBOARD",
        Style::default()
            .fg(theme.accent)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    for (key, action) in keys {
        lines.push(Line::from(vec![
            Span::styled(
                format!("{key:<16}"),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(action, Style::default().fg(theme.text)),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Sonora is pre-alpha. Audio, lyrics, and providers are not implemented yet.",
        Style::default().fg(theme.muted),
    )));

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
}

fn render_too_small(frame: &mut Frame<'_>, area: Rect, theme: Theme) {
    let lines = vec![
        Line::from(Span::styled(
            "SONORA",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Terminal too small",
            Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("Resize to at least {MIN_WIDTH}×{MIN_HEIGHT}"),
            Style::default().fg(theme.muted),
        )),
        Line::from(""),
        Line::from(Span::styled("q  quit", Style::default().fg(theme.muted))),
    ];

    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn panel_block(title: &str, theme: Theme) -> Block<'static> {
    Block::bordered()
        .title(
            Line::from(format!(" {title} "))
                .style(Style::default().fg(theme.text).add_modifier(Modifier::BOLD)),
        )
        .border_style(Style::default().fg(theme.border))
        .style(Style::default().bg(theme.surface))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;

    use super::*;
    use crate::config::Config;

    fn test_app() -> App {
        App::new(Config::default(), PathBuf::from("/tmp/sonora/config.toml"))
    }

    fn press(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn buffer_text(buffer: &Buffer) -> String {
        let mut text = String::with_capacity(buffer.content.len() + buffer.area.height as usize);
        for y in buffer.area.y..buffer.area.bottom() {
            for x in buffer.area.x..buffer.area.right() {
                text.push_str(buffer[(x, y)].symbol());
            }
            text.push('\n');
        }
        text
    }

    fn render_to_text(app: &App, width: u16, height: u16) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).expect("test terminal should initialize");

        terminal
            .draw(|frame| render(frame, app))
            .expect("frame should render");

        buffer_text(terminal.backend().buffer())
    }

    #[test]
    fn renders_the_shell_chrome() {
        let output = render_to_text(&test_app(), 100, 30);

        assert!(output.contains("SONORA"));
        assert!(output.contains("NAVIGATE"));
        assert!(output.contains("Nothing playing"));
        assert!(output.contains("PLAYBACK"));
        assert!(output.contains("No track loaded"));
        assert!(output.contains("00:00 / 00:00"));
    }

    #[test]
    fn collapses_the_sidebar_on_narrow_terminals() {
        let app = test_app();

        assert!(!render_to_text(&app, 77, 24).contains("NAVIGATE"));
        assert!(render_to_text(&app, 78, 24).contains("NAVIGATE"));
    }

    #[test]
    fn navigation_changes_the_content_panel() {
        let mut app = test_app();
        app.handle_key(press(KeyCode::Down));
        app.handle_key(press(KeyCode::Down));

        let output = render_to_text(&app, 100, 30);
        assert!(output.contains("QUEUE"));
        assert!(output.contains("Queue is empty"));
    }

    #[test]
    fn settings_shows_config_path_and_theme() {
        let mut app = test_app();
        app.handle_key(press(KeyCode::Up));

        let output = render_to_text(&app, 100, 30);
        assert!(output.contains("SETTINGS"));
        assert!(output.contains("CONFIGURATION"));
        assert!(output.contains("/tmp/sonora/config.toml"));
        assert!(output.contains("midnight"));
    }

    #[test]
    fn help_overlay_renders() {
        let mut app = test_app();
        app.handle_key(press(KeyCode::Char('?')));

        let output = render_to_text(&app, 100, 30);
        assert!(output.contains("KEYBOARD"));
        assert!(output.contains("Toggle this help"));
        assert!(output.contains("Audio, lyrics, and providers"));
    }

    #[test]
    fn too_small_screen_renders() {
        let output = render_to_text(&test_app(), 50, 15);

        assert!(output.contains("Terminal too small"));
        assert!(output.contains("60×20"));
    }

    #[test]
    fn every_section_renders_at_supported_sizes() {
        let sizes = [(60, 20), (78, 24), (100, 30), (140, 45)];

        for (width, height) in sizes {
            let mut app = test_app();

            for _ in Section::ALL {
                let _ = render_to_text(&app, width, height);
                app.handle_key(press(KeyCode::Down));
            }

            app.handle_key(press(KeyCode::Char('?')));
            let _ = render_to_text(&app, width, height);
        }
    }
}
