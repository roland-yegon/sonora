//! Audio engine boundary.
//!
//! This module will own the output device, the decoding pipeline, transport
//! state, and spectrum snapshots. The UI and lyrics engine will consume
//! immutable snapshots or channel messages rather than interacting with audio
//! devices directly.
//!
//! Candidate libraries are Rodio for output and Symphonia for decoding. They
//! are **not dependencies yet**: licensing, MSRV, ALSA compatibility, and
//! maintenance status will be evaluated before adoption.
//!
//! No audio functionality is implemented in the foundation milestone.

// Intentionally empty: the module documents the boundary before code is added.
