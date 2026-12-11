//! Sonora is a Linux-first terminal music player focused on local playback,
//! synchronized lyrics, and real-time audio visualization.
//!
//! The project is currently in its foundation stage: the crate structure,
//! release metadata, CI, and command-line bootstrap exist, but no audio or
//! terminal UI features are implemented yet.
//!
//! # Architecture
//!
//! Sonora is split into explicit subsystems so that provider integrations,
//! playback, and rendering can evolve independently:
//!
//! - [`app`] owns startup and, later, the application state machine.
//! - [`audio`] will own decoding, playback, transport state, and analysis.
//! - [`config`] will load and validate persistent user settings.
//! - [`lyrics`] will model timed lyrics and synchronize them with playback.
//! - [`providers`] will isolate local, YouTube, and Spotify metadata sources.
//! - [`ui`] will render the Ratatui interface and translate input into actions.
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
