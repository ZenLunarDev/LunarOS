//! Icon engine for LunarOS.
//!
//! This crate provides icon rendering support including
//! SVG/PNG icon parsing and icon theme management.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Icon identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct IconId(pub u32);

impl IconId {
    /// Creates a new icon identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw icon ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Initializes the icon engine.
pub fn init() {
    log::info!("Icon engine initialized");
}