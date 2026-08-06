//! Graphics subsystem for LunarOS.
//!
//! This crate provides the graphics subsystem for LunarOS.
//! It handles framebuffer management, display mode setting,
//! and basic rendering operations.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use core::fmt;

/// Framebuffer information.
#[derive(Debug, Clone, Copy)]
pub struct FramebufferInfo {
    /// The framebuffer address.
    pub address: usize,
    /// The framebuffer width in pixels.
    pub width: u32,
    /// The framebuffer height in pixels.
    pub height: u32,
    /// The bytes per pixel.
    pub bpp: u32,
    /// The pitch (bytes per row).
    pub pitch: u32,
}

impl FramebufferInfo {
    /// Creates a new framebuffer info.
    pub const fn new(address: usize, width: u32, height: u32, bpp: u32, pitch: u32) -> Self {
        Self {
            address,
            width,
            height,
            bpp,
            pitch,
        }
    }

    /// Returns the size of the framebuffer in bytes.
    pub fn size(&self) -> usize {
        (self.pitch * self.height) as usize
    }
}

/// Display mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayMode {
    /// The horizontal resolution.
    pub horizontal_resolution: u32,
    /// The vertical resolution.
    pub vertical_resolution: u32,
    /// The refresh rate in Hz.
    pub refresh_rate: u32,
    /// The bits per pixel.
    pub bpp: u32,
}

/// Pixel format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// RGB888 (red in lowest byte).
    Rgb888,
    /// BGR888 (blue in lowest byte).
    Bgr888,
    /// ARGB8888.
    Argb8888,
    /// RGBA8888.
    Rgba8888,
    /// BGRA8888.
    Bgra8888,
}

/// Color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    /// Creates a new opaque color.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::new(r, g, b, 255)
    }

    /// Returns black.
    pub const fn black() -> Self {
        Self::rgb(0, 0, 0)
    }

    /// Returns white.
    pub const fn white() -> Self {
        Self::rgb(255, 255, 255)
    }

    /// Returns red.
    pub const fn red() -> Self {
        Self::rgb(255, 0, 0)
    }

    /// Returns green.
    pub const fn green() -> Self {
        Self::rgb(0, 255, 0)
    }

    /// Returns blue.
    pub const fn blue() -> Self {
        Self::rgb(0, 0, 255)
    }

    /// Converts the color to a 32-bit value (RGBA).
    pub fn to_rgba(&self) -> u32 {
        ((self.r as u32) << 24) | ((self.g as u32) << 16) | ((self.b as u32) << 8) | (self.a as u32)
    }

    /// Converts the color to a 32-bit value (ARGB).
    pub fn to_argb(&self) -> u32 {
        ((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// Converts the color to a 32-bit value (BGRA).
    pub fn to_bgra(&self) -> u32 {
        ((self.b as u32) << 24) | ((self.g as u32) << 16) | ((self.r as u32) << 8) | (self.a as u32)
    }
}

/// Graphics context.
pub struct GraphicsContext {
    /// The framebuffer info.
    pub fb: FramebufferInfo,
    /// The pixel format.
    pub format: PixelFormat,
}

impl GraphicsContext {
    /// Creates a new graphics context.
    pub const fn new(fb: FramebufferInfo, format: PixelFormat) -> Self {
        Self { fb, format }
    }

    /// Draws a pixel at the given coordinates.
    pub fn draw_pixel(&self, x: u32, y: u32, color: Color) {
        if x >= self.fb.width || y >= self.fb.height {
            return;
        }

        let offset = (y * self.fb.pitch + x * self.fb.bpp) as usize;
        let ptr = (self.fb.address + offset) as *mut u32;

        let pixel = match self.format {
            PixelFormat::Rgb888 => (color.r as u32) << 16 | (color.g as u32) << 8 | (color.b as u32),
            PixelFormat::Bgr888 => (color.b as u32) << 16 | (color.g as u32) << 8 | (color.r as u32),
            PixelFormat::Argb8888 => color.to_argb(),
            PixelFormat::Rgba8888 => color.to_rgba(),
            PixelFormat::Bgra8888 => color.to_bgra(),
        };

        unsafe {
            ptr.write_volatile(pixel);
        }
    }

    /// Fills a rectangle with a color.
    pub fn fill_rect(&self, x: u32, y: u32, width: u32, height: u32, color: Color) {
        for dy in 0..height {
            for dx in 0..width {
                self.draw_pixel(x + dx, y + dy, color);
            }
        }
    }

    /// Clears the screen with a color.
    pub fn clear(&self, color: Color) {
        self.fill_rect(0, 0, self.fb.width, self.fb.height, color);
    }
}

/// The global graphics context.
static mut GRAPHICS_CONTEXT: Option<GraphicsContext> = None;

/// Initializes the graphics subsystem.
pub fn init() {
    log::info!("Graphics subsystem initialized");
}

/// Sets the framebuffer.
pub fn set_framebuffer(fb: FramebufferInfo, format: PixelFormat) {
    unsafe {
        GRAPHICS_CONTEXT = Some(GraphicsContext::new(fb, format));
    }
    log::info!("Framebuffer set: {}x{} @ 0x{:x}", fb.width, fb.height, fb.address);
}

/// Gets the current graphics context.
pub fn context() -> Option<&'static GraphicsContext> {
    unsafe { GRAPHICS_CONTEXT.as_ref() }
}

/// Gets the current graphics context (mutable).
pub fn context_mut() -> Option<&'static mut GraphicsContext> {
    unsafe { GRAPHICS_CONTEXT.as_mut() }
}

/// Gets the current framebuffer info.
pub fn get_framebuffer() -> Option<FramebufferInfo> {
    unsafe { GRAPHICS_CONTEXT.as_ref().map(|ctx| ctx.fb) }
}

/// Sets the display mode.
pub fn set_display_mode(mode: &DisplayMode) -> Result<FramebufferInfo, ()> {
    log::debug!("Setting display mode: {}x{} {}bpp", mode.horizontal_resolution, mode.vertical_resolution, mode.bpp);
    Err(())
}
