//! Command-line argument parsing.
//!
//! Only help and version flags are supported; other options are rejected until
//! they are implemented. The parser is intentionally dependency-free; it will
//! grow as runtime options such as a configuration path or an initial track are
//! added.

use std::ffi::OsString;
use std::fmt;

/// A top-level action requested on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Start the interactive player.
    Run,
    /// Print usage information and exit.
    Help,
    /// Print the version and exit.
    Version,
}

/// An error produced while parsing command-line arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// An unrecognized option beginning with `-` was supplied.
    UnknownOption(OsString),
    /// A positional or extra argument was supplied.
    UnexpectedArgument(OsString),
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownOption(option) => {
                write!(
                    formatter,
                    "unrecognized option '{}'",
                    option.to_string_lossy()
                )
            }
            Self::UnexpectedArgument(argument) => write!(
                formatter,
                "unexpected argument '{}'",
                argument.to_string_lossy()
            ),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses command-line arguments, excluding the executable name.
///
/// With no arguments Sonora starts in interactive mode. Help and version flags
/// are accepted in both their short and long forms. Any other argument is
/// rejected until the corresponding option is implemented.
///
/// # Errors
///
/// Returns [`ParseError`] when an unknown option or an unexpected argument is
/// supplied.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, ParseError> {
    let mut args = args.into_iter();

    let Some(argument) = args.next() else {
        return Ok(Command::Run);
    };

    let command = if argument == "--help" || argument == "-h" {
        Command::Help
    } else if argument == "--version" || argument == "-V" {
        Command::Version
    } else if argument.to_string_lossy().starts_with('-') {
        return Err(ParseError::UnknownOption(argument));
    } else {
        return Err(ParseError::UnexpectedArgument(argument));
    };

    if let Some(extra) = args.next() {
        return Err(ParseError::UnexpectedArgument(extra));
    }

    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn defaults_to_interactive_mode() {
        assert_eq!(parse(arguments(&[])), Ok(Command::Run));
    }

    #[test]
    fn parses_help_flags() {
        assert_eq!(parse(arguments(&["--help"])), Ok(Command::Help));
        assert_eq!(parse(arguments(&["-h"])), Ok(Command::Help));
    }

    #[test]
    fn parses_version_flags() {
        assert_eq!(parse(arguments(&["--version"])), Ok(Command::Version));
        assert_eq!(parse(arguments(&["-V"])), Ok(Command::Version));
    }

    #[test]
    fn rejects_unknown_options() {
        assert_eq!(
            parse(arguments(&["--unknown"])),
            Err(ParseError::UnknownOption(OsString::from("--unknown")))
        );
    }

    #[test]
    fn rejects_positional_arguments() {
        assert_eq!(
            parse(arguments(&["track.flac"])),
            Err(ParseError::UnexpectedArgument(OsString::from("track.flac")))
        );
    }

    #[test]
    fn rejects_extra_arguments() {
        assert_eq!(
            parse(arguments(&["--help", "--version"])),
            Err(ParseError::UnexpectedArgument(OsString::from("--version")))
        );
    }
}
