//! 2D rendering engine for LunarOS.
//!
//! This crate provides a 2D rendering engine with support
//! for vector graphics, raster operations, and basic
//! drawing primitives.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// A 2D point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// The x coordinate.
    pub x: f32,
    /// The y coordinate.
    pub y: f32,
}

impl Point {
    /// Creates a new point.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// A 2D rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// The x coordinate of the top-left corner.
    pub x: f32,
    /// The y coordinate of the top-left corner.
    pub y: f32,
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
}

impl Rect {
    /// Creates a new rectangle.
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }
}

/// A color in RGBA format.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Color {
    /// The red component (0-255).
    pub r: u8,
    /// The green component (0-255).
    pub g: u8,
    /// The blue component (0-255).
    pub b: u8,
    /// The alpha component (0-255).
    pub a: u8,
}

impl Color {
    /// Creates a new color.
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Black color.
    pub const BLACK: Color = Color::new(0, 0, 0, 255);
    /// White color.
    pub const WHITE: Color = Color::new(255, 255, 255, 255);
    /// Red color.
    pub const RED: Color = Color::new(255, 0, 0, 255);
    /// Green color.
    pub const GREEN: Color = Color::new(0, 255, 0, 255);
    /// Blue color.
    pub const BLUE: Color = Color::new(0, 0, 255, 255);
}

/// A rendering context.
pub struct RenderContext {
    /// The framebuffer address.
    pub framebuffer: usize,
    /// The framebuffer width.
    pub width: u32,
    /// The framebuffer height.
    pub height: u32,
    /// The bytes per pixel.
    pub bpp: u32,
}

impl RenderContext {
    /// Creates a new rendering context.
    pub const fn new(
        framebuffer: usize,
        width: u32,
        height: u32,
        bpp: u32,
    ) -> Self {
        Self {
            framebuffer,
            width,
            height,
            bpp,
        }
    }

    /// Clears the framebuffer with the given color.
    pub fn clear(&mut self, color: Color) {
        log::debug!("Clearing framebuffer");
    }

    /// Draws a filled rectangle.
    pub fn fill_rect(&mut self, rect: &Rect, color: Color) {
        log::debug!("Drawing filled rectangle");
    }

    /// Draws a pixel.
    pub fn draw_pixel(&mut self, x: u32, y: u32, color: Color) {
        log::debug!("Drawing pixel at ({}, {})", x, y);
    }
}

/// Initializes the rendering subsystem.
pub fn init() {
    log::info!("Rendering subsystem initialized");
}