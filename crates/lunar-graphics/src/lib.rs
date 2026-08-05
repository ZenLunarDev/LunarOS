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
#![deny(rustdoc::missing_crate_level_docs)]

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

/// Initializes the graphics subsystem.
pub fn init() {
    log::info!("Graphics subsystem initialized");
}

/// Sets the display mode.
pub fn set_display_mode(mode: &DisplayMode) -> Result<FramebufferInfo, ()> {
    log::debug!("Setting display mode: {}x{} {}bpp", mode.horizontal_resolution, mode.vertical_resolution, mode.bpp);
    Err(())
}

/// Gets the current framebuffer information.
pub fn get_framebuffer() -> Option<FramebufferInfo> {
    None
}