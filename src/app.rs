//! Application bootstrap and lifecycle.
//!
//! The event loop, application state, and terminal setup will live here. During
//! the foundation milestone this module only maps a parsed command to a
//! user-facing action, keeping the binary honest about what is implemented.

use std::ffi::OsString;
use std::process::ExitCode;

use crate::cli::{self, Command};

const HELP: &str = "\
Sonora — a terminal music player

Usage: sonora [OPTIONS]

Options:
  -h, --help     Print help
  -V, --version  Print version
";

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
        Ok(Command::Run) => {
            eprintln!(
                "sonora: the interactive player is not implemented yet; \
                 see the roadmap in README.md"
            );
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("sonora: {error}");
            eprintln!("Try 'sonora --help' for more information.");
            ExitCode::from(2)
        }
    }
}
