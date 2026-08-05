//! Public API definitions for LunarOS.
//!
//! This crate provides the public API definitions and FFI
//! bindings for LunarOS applications.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// API version.
pub const API_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initializes the public API.
pub fn init() {
    log::info!("Public API initialized");
}