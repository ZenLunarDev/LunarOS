//! Application SDK for LunarOS.
//!
//! This crate provides the LunarSDK application development
//! kit with native APIs for window management, graphics,
//! input, clipboard, audio, networking, and more.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// SDK version.
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initializes the SDK.
pub fn init() {
    log::info!("SDK initialized");
}