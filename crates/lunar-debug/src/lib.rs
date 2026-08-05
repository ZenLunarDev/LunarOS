//! Debugging utilities for LunarOS.
//!
//! This crate provides debugging utilities including
//! serial port logging, debug console, and printf-style
//! debugging output.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Initializes the debug subsystem.
pub fn init() {
    log::info!("Debug subsystem initialized");
}

/// Prints a debug message to the serial port.
pub fn serial_print(args: fmt::Arguments) {
    // Implementation: write to serial port
}

/// Prints a debug message to the console.
pub fn console_print(args: fmt::Arguments) {
    // Implementation: write to console
}