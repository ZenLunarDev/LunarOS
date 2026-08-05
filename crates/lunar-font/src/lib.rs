//! Font engine for LunarOS.
//!
//! This crate provides font rendering support including
//! TrueType/OpenType font parsing, glyph rendering, and
//! text shaping.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Font identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct FontId(pub u32);

impl FontId {
    /// Creates a new font identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw font ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Glyph metrics.
#[derive(Debug, Clone, Copy)]
pub struct GlyphMetrics {
    /// The advance width.
    pub advance_width: f32,
    /// The advance height.
    pub advance_height: f32,
    /// The bearing X.
    pub bearing_x: f32,
    /// The bearing Y.
    pub bearing_y: f32,
    /// The glyph width.
    pub width: f32,
    /// The glyph height.
    pub height: f32,
}

/// Initializes the font engine.
pub fn init() {
    log::info!("Font engine initialized");
}

/// Loads a font from memory.
pub fn load_font(data: &[u8]) -> Result<FontId, ()> {
    log::debug!("Loading font from memory");
    Err(())
}

/// Renders a glyph.
pub fn render_glyph(font: FontId, glyph: char, size: f32) -> Result<GlyphMetrics, ()> {
    log::debug!("Rendering glyph '{}'", glyph);
    Err(())
}