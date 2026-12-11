# Changelog

All notable changes to Sonora are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project intends to follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Repository foundation: library/binary split and subsystem module boundaries.
- Interactive Ratatui/Crossterm shell with responsive layout, section
  navigation, help overlay, theme cycling, and panic-safe terminal restoration.
- TOML configuration loading from the XDG configuration directory with strict
  validation and three built-in themes.
- Unit and binary-level tests for command-line, configuration, application
  state, and rendering behavior.
- CI for formatting, Clippy, tests, documentation, and the minimum supported
  Rust version.
- Dual MIT/Apache-2.0 licensing, contributor guidance, and project
  documentation.

### Changed

- Raised the MSRV to Rust 1.88 for Ratatui 0.30.
- Added Ratatui, Crossterm, Serde, TOML, and thiserror as runtime dependencies.
- Interactive mode now requires a terminal and reports a clear error otherwise.

[Unreleased]: https://github.com/roland-yegon/sonora/commits/main
