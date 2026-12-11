//! Timed lyrics model and playback synchronization.
//!
//! Lyrics are represented as text lines with start timestamps. The active line
//! is derived from the playback position, so parsing and synchronization can
//! be tested as pure logic without an audio device or terminal.
//!
//! The first supported source will be local `.lrc` files. Provider-backed
//! lyrics may be added later through the provider layer, but must respect the
//! terms of the service that supplies them.
//!
//! No lyrics functionality is implemented in the foundation milestone.

// Intentionally empty: the module documents the boundary before code is added.
