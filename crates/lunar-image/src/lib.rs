//! Image decoding and rendering for LunarOS.
//!
//! This crate provides image decoding and rendering support
//! for common image formats including PNG, JPEG, and BMP.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Image format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    /// PNG format.
    Png,
    /// JPEG format.
    Jpeg,
    /// BMP format.
    Bmp,
}

/// Image data.
pub struct ImageData {
    /// The image width.
    pub width: u32,
    /// The image height.
    pub height: u32,
    /// The pixel data.
    pub pixels: &'static [u8],
}

/// Initializes the image engine.
pub fn init() {
    log::info!("Image engine initialized");
}