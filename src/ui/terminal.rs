//! Terminal setup and restoration.
//!
//! Ratatui's `try_init` installs a panic hook, enables raw mode, and enters the
//! alternate screen. This wrapper additionally hides the cursor and guarantees
//! restoration when the application exits, including through `?`-based error
//! paths.

use std::io;

use ratatui::{DefaultTerminal, Frame};
use thiserror::Error;

/// Failures that can occur while preparing or driving the terminal.
#[derive(Debug, Error)]
pub(crate) enum TerminalError {
    /// The terminal could not be initialized.
    #[error("failed to initialize the terminal: {0}")]
    Init(#[source] io::Error),
    /// The cursor could not be hidden.
    #[error("failed to hide the terminal cursor: {0}")]
    HideCursor(#[source] io::Error),
    /// A draw or event operation failed.
    #[error("terminal I/O failed: {0}")]
    Io(#[from] io::Error),
}

/// Owns the terminal for the lifetime of the interactive application.
pub(crate) struct TerminalSession {
    terminal: DefaultTerminal,
}

impl TerminalSession {
    /// Initializes the terminal and hides the cursor.
    pub(crate) fn enter() -> Result<Self, TerminalError> {
        let mut terminal = match ratatui::try_init() {
            Ok(terminal) => terminal,
            Err(source) => {
                let _ = ratatui::try_restore();
                return Err(TerminalError::Init(source));
            }
        };

        if let Err(source) = terminal.hide_cursor() {
            let _ = ratatui::try_restore();
            return Err(TerminalError::HideCursor(source));
        }

        Ok(Self { terminal })
    }

    /// Draws one frame.
    pub(crate) fn draw(
        &mut self,
        render: impl FnOnce(&mut Frame<'_>),
    ) -> Result<(), TerminalError> {
        self.terminal
            .draw(render)
            .map(|_| ())
            .map_err(TerminalError::Io)
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = self.terminal.show_cursor();
        let _ = ratatui::try_restore();
    }
}
