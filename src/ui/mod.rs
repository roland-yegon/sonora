//! Terminal user interface.
//!
//! This module will render application state with Ratatui and translate
//! Crossterm input events into application actions. Rendering must stay
//! independent of playback internals so layouts and widgets can be tested with
//! synthetic state.
//!
//! Visual design decisions, including color tokens, spacing rules, and layout
//! constraints, will be centralized here rather than duplicated across
//! widgets.
//!
//! No rendering functionality is implemented in the foundation milestone.

// Intentionally empty: the module documents the boundary before code is added.
