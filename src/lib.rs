//! Sonora is a Linux-first terminal music player focused on local playback,
//! synchronized lyrics, and real-time audio visualization.
//!
//! The project is currently pre-alpha: the interactive terminal shell and
//! TOML configuration are implemented, but audio playback, lyrics,
//! visualization, and provider integrations are still ahead.
//!
//! # Architecture
//!
//! Sonora is split into explicit subsystems so that provider integrations,
//! playback, and rendering can evolve independently:
//!
//! - [`app`] owns startup, navigation state, and the terminal event loop.
//! - [`audio`] will own decoding, playback, transport state, and analysis.
//! - [`config`] loads and validates persistent user settings.
//! - [`lyrics`] will model timed lyrics and synchronize them with playback.
//! - [`providers`] will isolate local, YouTube, and Spotify metadata sources.
//! - [`ui`] renders the Ratatui interface and owns theme definitions.
//! - [`cli`] parses the small set of command-line options that precede the UI.
//!
//! External integrations must not leak into the audio engine or renderer; they
//! communicate through stable, testable data types owned by this crate.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod app;
pub mod audio;
pub mod cli;
pub mod config;
pub mod lyrics;
pub mod providers;
pub mod ui;
