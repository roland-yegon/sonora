//! Color palettes for Sonora's built-in themes.
//!
//! Themes expose semantic colors rather than raw role names. Widgets should ask
//! for `accent`, `muted`, or `surface` instead of embedding palette values, so
//! adding a theme never requires touching rendering code.

use ratatui::style::Color;

use crate::config::ThemeName;

/// The semantic colors used by the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    /// The terminal-wide background.
    pub background: Color,
    /// Raised panel backgrounds.
    pub surface: Color,
    /// Selected rows and other subtly raised areas.
    pub surface_alt: Color,
    /// Panel borders and separators.
    pub border: Color,
    /// Primary text.
    pub text: Color,
    /// Secondary text and metadata.
    pub muted: Color,
    /// The primary accent used for selection and key hints.
    pub accent: Color,
    /// A secondary accent for status and decorative emphasis.
    pub accent_soft: Color,
}

impl Theme {
    /// Returns the palette for `name`.
    #[must_use]
    pub const fn from_name(name: ThemeName) -> Self {
        match name {
            ThemeName::Midnight => Self {
                background: rgb(11, 15, 20),
                surface: rgb(17, 22, 30),
                surface_alt: rgb(24, 32, 43),
                border: rgb(39, 50, 64),
                text: rgb(218, 226, 235),
                muted: rgb(111, 127, 145),
                accent: rgb(122, 162, 247),
                accent_soft: rgb(187, 154, 247),
            },
            ThemeName::Ember => Self {
                background: rgb(16, 11, 12),
                surface: rgb(26, 17, 19),
                surface_alt: rgb(38, 24, 28),
                border: rgb(63, 36, 44),
                text: rgb(240, 226, 224),
                muted: rgb(155, 124, 130),
                accent: rgb(255, 158, 100),
                accent_soft: rgb(247, 118, 142),
            },
            ThemeName::Mono => Self {
                background: rgb(10, 10, 10),
                surface: rgb(20, 20, 20),
                surface_alt: rgb(30, 30, 30),
                border: rgb(55, 55, 55),
                text: rgb(229, 229, 229),
                muted: rgb(140, 140, 140),
                accent: rgb(245, 245, 245),
                accent_soft: rgb(194, 194, 194),
            },
        }
    }
}

const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color::Rgb(red, green, blue)
}
