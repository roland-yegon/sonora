//! Persistent configuration, defaults, and filesystem paths.
//!
//! Configuration is stored as TOML in the XDG configuration directory:
//! `$XDG_CONFIG_HOME/sonora/config.toml`, falling back to
//! `$HOME/.config/sonora/config.toml`. A missing file is not an error; Sonora
//! starts with defaults. An existing but unreadable or invalid file is an
//! error so that user mistakes are never silently ignored.

use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// The built-in visual themes.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeName {
    /// Deep navy surfaces with blue and violet accents.
    #[default]
    Midnight,
    /// Warm charcoal surfaces with amber and coral accents.
    Ember,
    /// A restrained grayscale palette.
    Mono,
}

impl ThemeName {
    /// All themes, in cycle order.
    pub const ALL: [Self; 3] = [Self::Midnight, Self::Ember, Self::Mono];

    /// Returns the next theme in cycle order.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Midnight => Self::Ember,
            Self::Ember => Self::Mono,
            Self::Mono => Self::Midnight,
        }
    }
}

impl fmt::Display for ThemeName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Midnight => "midnight",
            Self::Ember => "ember",
            Self::Mono => "mono",
        })
    }
}

/// User-configurable settings loaded from `config.toml`.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// The active visual theme.
    pub theme: ThemeName,
}

impl Config {
    /// Loads configuration from `path`.
    ///
    /// A missing file yields [`Config::default`]. Read and parse failures are
    /// returned with the path attached.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] when the file exists but cannot be read or
    /// parsed.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(source) => {
                return Err(ConfigError::Read {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };

        toml::from_str(&contents).map_err(|source| ConfigError::Parse {
            path: path.to_path_buf(),
            source,
        })
    }

    /// Parses configuration from a TOML string.
    ///
    /// # Errors
    ///
    /// Returns a TOML deserialization error when the document is malformed,
    /// contains unknown fields, or has an unsupported theme.
    pub fn parse(contents: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(contents)
    }
}

/// Errors produced while locating, reading, or parsing configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// Neither `XDG_CONFIG_HOME` nor `HOME` provides a usable directory.
    #[error("could not determine the configuration directory; set HOME or XDG_CONFIG_HOME")]
    MissingConfigDirectory,
    /// The configuration file exists but could not be read.
    #[error("failed to read configuration file '{}': {source}", path.display())]
    Read {
        /// The file that could not be read.
        path: PathBuf,
        /// The underlying I/O failure.
        #[source]
        source: io::Error,
    },
    /// The configuration file is not valid TOML for Sonora.
    #[error("failed to parse configuration file '{}': {source}", path.display())]
    Parse {
        /// The file that could not be parsed.
        path: PathBuf,
        /// The underlying TOML failure.
        #[source]
        source: toml::de::Error,
    },
}

/// Returns the default Sonora configuration path.
///
/// `XDG_CONFIG_HOME` is honored when it is an absolute path. Otherwise the
/// path falls back to `$HOME/.config`.
///
/// # Errors
///
/// Returns [`ConfigError::MissingConfigDirectory`] when neither a usable
/// `XDG_CONFIG_HOME` nor `HOME` is set.
pub fn config_file_path() -> Result<PathBuf, ConfigError> {
    let xdg_config_home = env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let home = env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);

    config_file_path_from(xdg_config_home, home)
}

fn config_file_path_from(
    xdg_config_home: Option<PathBuf>,
    home: Option<PathBuf>,
) -> Result<PathBuf, ConfigError> {
    let base = xdg_config_home
        .filter(|path| path.is_absolute())
        .or_else(|| home.map(|home| home.join(".config")))
        .ok_or(ConfigError::MissingConfigDirectory)?;

    Ok(base.join("sonora").join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    #[test]
    fn empty_document_uses_defaults() {
        assert_eq!(
            Config::parse("").expect("empty config should parse"),
            Config::default()
        );
        assert_eq!(Config::default().theme, ThemeName::Midnight);
    }

    #[test]
    fn parses_every_theme_name() {
        for theme in ThemeName::ALL {
            let document = format!("theme = \"{theme}\"");
            assert_eq!(
                Config::parse(&document).expect("theme should parse").theme,
                theme
            );
        }
    }

    #[test]
    fn rejects_unknown_fields() {
        let error = Config::parse("theme = \"midnight\"\ncolour = \"blue\"\n")
            .expect_err("unknown field should be rejected");
        assert!(error.to_string().contains("unknown field"));
    }

    #[test]
    fn rejects_unknown_themes() {
        let error = Config::parse("theme = \"neon\"\n").expect_err("unknown theme should fail");
        assert!(error.to_string().contains("unknown variant"));
    }

    #[test]
    fn missing_file_uses_defaults() {
        let config = Config::load(&fixture("does-not-exist.toml"))
            .expect("a missing configuration file should use defaults");
        assert_eq!(config, Config::default());
    }

    #[test]
    fn loads_theme_from_fixture() {
        let config = Config::load(&fixture("config.toml")).expect("fixture should load");
        assert_eq!(config.theme, ThemeName::Ember);
    }

    #[test]
    fn reports_parse_errors_with_the_path() {
        let path = fixture("invalid.toml");
        let error = Config::load(&path).expect_err("invalid fixture should fail");
        let message = error.to_string();
        assert!(message.contains("failed to parse configuration file"));
        assert!(message.contains("invalid.toml"));
    }

    #[test]
    fn themes_cycle_in_order() {
        assert_eq!(ThemeName::Midnight.next(), ThemeName::Ember);
        assert_eq!(ThemeName::Ember.next(), ThemeName::Mono);
        assert_eq!(ThemeName::Mono.next(), ThemeName::Midnight);
    }

    #[test]
    fn absolute_xdg_config_home_wins() {
        let path = config_file_path_from(
            Some(PathBuf::from("/xdg/config")),
            Some(PathBuf::from("/home/roland")),
        )
        .expect("path should resolve");

        assert_eq!(path, Path::new("/xdg/config/sonora/config.toml"));
    }

    #[test]
    fn relative_xdg_config_home_falls_back_to_home() {
        let path = config_file_path_from(
            Some(PathBuf::from("relative/config")),
            Some(PathBuf::from("/home/roland")),
        )
        .expect("path should resolve");

        assert_eq!(path, Path::new("/home/roland/.config/sonora/config.toml"));
    }

    #[test]
    fn missing_home_is_reported() {
        let error = config_file_path_from(None, None)
            .expect_err("missing HOME and XDG_CONFIG_HOME should fail");

        assert!(matches!(error, ConfigError::MissingConfigDirectory));
    }
}
