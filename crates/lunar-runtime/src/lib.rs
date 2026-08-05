//! Runtime support for LunarOS.
//!
//! This crate provides runtime support including system
//! initialization, shutdown, and core service management.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Initializes the runtime.
pub fn init() {
    log::info!("Runtime initialized");
}

/// Shuts down the runtime.
pub fn shutdown() {
    log::info!("Runtime shutting down");
}