//! Application bootstrap, state, and terminal event loop.
//!
//! The interactive shell owns navigation, overlays, and session-level theme
//! changes. Audio, lyrics, and provider work will be attached here behind
//! explicit subsystem boundaries.

use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use thiserror::Error;

use crate::cli::{self, Command};
use crate::config::{self, Config, ConfigError, ThemeName};
use crate::ui::terminal::{TerminalError, TerminalSession};
use crate::ui::theme::Theme;
use crate::ui::{self};

const HELP: &str = "\
Sonora — a terminal music player

Usage: sonora [OPTIONS]

Options:
  -h, --help     Print help
  -V, --version  Print version
";

/// A navigable section of the application shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// The main playback and lyrics view.
    NowPlaying,
    /// The local music library.
    Library,
    /// The playback queue.
    Queue,
    /// Configuration and appearance.
    Settings,
}

impl Section {
    /// All sections in navigation order.
    pub const ALL: [Self; 4] = [Self::NowPlaying, Self::Library, Self::Queue, Self::Settings];

    /// The human-readable section title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::NowPlaying => "Now Playing",
            Self::Library => "Library",
            Self::Queue => "Queue",
            Self::Settings => "Settings",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::NowPlaying => 0,
            Self::Library => 1,
            Self::Queue => 2,
            Self::Settings => 3,
        }
    }

    const fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    const fn previous(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

/// Runtime state for the interactive shell.
pub struct App {
    config: Config,
    config_path: PathBuf,
    section: Section,
    theme: Theme,
    help_visible: bool,
    quit: bool,
}

impl App {
    /// Creates the application from loaded configuration and its source path.
    #[must_use]
    pub fn new(config: Config, config_path: PathBuf) -> Self {
        let theme = Theme::from_name(config.theme);

        Self {
            config,
            config_path,
            section: Section::NowPlaying,
            theme,
            help_visible: false,
            quit: false,
        }
    }

    /// Handles a keyboard event.
    ///
    /// Non-press events are ignored. Ctrl+C quits from any state. When the help
    /// overlay is open, navigation is intentionally disabled.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }

        if self.help_visible {
            match key.code {
                KeyCode::Esc | KeyCode::Char('?') => self.help_visible = false,
                KeyCode::Char('q' | 'Q') => self.quit = true,
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('q' | 'Q') => self.quit = true,
            KeyCode::Char('?') => self.help_visible = true,
            KeyCode::Char('t' | 'T') => {
                self.config.theme = self.config.theme.next();
                self.theme = Theme::from_name(self.config.theme);
            }
            KeyCode::Up | KeyCode::Char('k') => self.section = self.section.previous(),
            KeyCode::Down | KeyCode::Char('j') => self.section = self.section.next(),
            KeyCode::Tab => self.section = self.section.next(),
            KeyCode::BackTab => self.section = self.section.previous(),
            _ => {}
        }
    }

    /// Whether the user has requested shutdown.
    #[must_use]
    pub fn should_quit(&self) -> bool {
        self.quit
    }

    /// The active section.
    #[must_use]
    pub fn section(&self) -> Section {
        self.section
    }

    /// The active theme palette.
    #[must_use]
    pub fn theme(&self) -> Theme {
        self.theme
    }

    /// The active theme name.
    #[must_use]
    pub fn theme_name(&self) -> ThemeName {
        self.config.theme
    }

    /// The configuration file Sonora attempted to load.
    #[must_use]
    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    /// Whether the help overlay is visible.
    #[must_use]
    pub fn help_visible(&self) -> bool {
        self.help_visible
    }
}

/// Starts Sonora using command-line arguments that exclude the executable name.
///
/// Returns a process exit code. Argument errors use exit code 2, following the
/// convention used by many command-line tools.
pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    match cli::parse(args) {
        Ok(Command::Help) => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("sonora {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Command::Run) => match run_interactive() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("sonora: {error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("sonora: {error}");
            eprintln!("Try 'sonora --help' for more information.");
            ExitCode::from(2)
        }
    }
}

fn run_interactive() -> Result<(), AppError> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(AppError::NotATerminal);
    }

    let config_path = config::config_file_path()?;
    let config = Config::load(&config_path)?;
    let mut app = App::new(config, config_path);
    let mut terminal = TerminalSession::enter()?;

    while !app.should_quit() {
        terminal.draw(|frame| ui::render(frame, &app))?;

        match event::read().map_err(AppError::Event)? {
            Event::Key(key) => app.handle_key(key),
            Event::Resize(_, _) => {}
            _ => {}
        }
    }

    Ok(())
}

#[derive(Debug, Error)]
enum AppError {
    #[error("standard input and output must be a terminal; run Sonora interactively")]
    NotATerminal,
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Terminal(#[from] TerminalError),
    #[error("failed to read a terminal event: {0}")]
    Event(#[source] io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::new(Config::default(), PathBuf::from("/tmp/sonora/config.toml"))
    }

    fn press(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn starts_on_now_playing_with_help_hidden() {
        let app = app();

        assert_eq!(app.section(), Section::NowPlaying);
        assert_eq!(app.theme_name(), ThemeName::Midnight);
        assert!(!app.help_visible());
        assert!(!app.should_quit());
    }

    #[test]
    fn uses_the_configured_theme() {
        let config = Config {
            theme: ThemeName::Ember,
        };
        let app = App::new(config, PathBuf::from("/tmp/sonora/config.toml"));

        assert_eq!(app.theme_name(), ThemeName::Ember);
        assert_eq!(app.theme(), Theme::from_name(ThemeName::Ember));
    }

    #[test]
    fn q_quits() {
        let mut app = app();
        app.handle_key(press(KeyCode::Char('q')));
        assert!(app.should_quit());
    }

    #[test]
    fn ctrl_c_quits() {
        let mut app = app();
        app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app.should_quit());
    }

    #[test]
    fn release_events_are_ignored() {
        let mut app = app();
        app.handle_key(KeyEvent::new_with_kind(
            KeyCode::Char('q'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        ));

        assert!(!app.should_quit());
    }

    #[test]
    fn help_toggles_and_blocks_navigation() {
        let mut app = app();

        app.handle_key(press(KeyCode::Char('?')));
        assert!(app.help_visible());

        app.handle_key(press(KeyCode::Down));
        assert_eq!(app.section(), Section::NowPlaying);

        app.handle_key(press(KeyCode::Esc));
        assert!(!app.help_visible());

        app.handle_key(press(KeyCode::Down));
        assert_eq!(app.section(), Section::Library);
    }

    #[test]
    fn navigation_wraps_in_both_directions() {
        let mut app = app();

        app.handle_key(press(KeyCode::Up));
        assert_eq!(app.section(), Section::Settings);

        app.handle_key(press(KeyCode::Down));
        assert_eq!(app.section(), Section::NowPlaying);

        app.handle_key(press(KeyCode::Tab));
        assert_eq!(app.section(), Section::Library);

        app.handle_key(press(KeyCode::BackTab));
        assert_eq!(app.section(), Section::NowPlaying);

        app.handle_key(press(KeyCode::Char('j')));
        assert_eq!(app.section(), Section::Library);

        app.handle_key(press(KeyCode::Char('k')));
        assert_eq!(app.section(), Section::NowPlaying);
    }

    #[test]
    fn theme_cycle_updates_palette() {
        let mut app = app();

        app.handle_key(press(KeyCode::Char('t')));
        assert_eq!(app.theme_name(), ThemeName::Ember);
        assert_eq!(app.theme(), Theme::from_name(ThemeName::Ember));

        app.handle_key(press(KeyCode::Char('t')));
        assert_eq!(app.theme_name(), ThemeName::Mono);

        app.handle_key(press(KeyCode::Char('t')));
        assert_eq!(app.theme_name(), ThemeName::Midnight);
    }
}
