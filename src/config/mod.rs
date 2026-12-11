//! Persistent configuration, defaults, and filesystem paths.
//!
//! Configuration will cover themes, key bindings, playback preferences, and
//! provider settings. It must be loadable and testable without a terminal or
//! audio device.
//!
//! Planned decisions:
//!
//! - TOML as the human-editable format, with `serde` for serialization.
//! - XDG-compliant locations for configuration, cache, and data files.
//! - Explicit validation with actionable error messages.
//! - Environment overrides for tests and development.
//!
//! No configuration code is implemented in the foundation milestone.

// Intentionally empty: the module documents the boundary before code is added.
