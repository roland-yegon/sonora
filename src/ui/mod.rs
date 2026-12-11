//! Terminal user interface.
//!
//! Rendering is a pure function of application state: one frame is drawn at a
//! time, while the event loop in [`crate::app`] owns input and lifecycle.
//! Themes live in [`theme`], and terminal setup/restoration lives in the
//! crate-private `terminal` module.
//!
//! The interface is intentionally static in this milestone. Animations and
//! visualization will be added only when playback can drive them.

mod render;
pub(crate) mod terminal;
pub mod theme;

pub(crate) use render::render;
