//! External music providers.
//!
//! Providers are responsible for search, metadata, and, only where permitted,
//! stream resolution. They will return normalized Sonora types so that
//! provider-specific response shapes never leak into the audio engine, lyrics
//! engine, or renderer.
//!
//! Supported integrations will use official or otherwise sanctioned interfaces
//! only. Sonora will not bypass DRM, circumvent provider restrictions, or
//! extract streams in violation of a service's terms. Spotify playback in
//! particular depends on the official API and may be limited or unavailable.
//!
//! No provider functionality is implemented in the foundation milestone.

// Intentionally empty: the module documents the boundary before code is added.
