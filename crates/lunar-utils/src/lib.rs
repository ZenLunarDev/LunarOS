//! Utility functions for LunarOS.
//!
//! This crate provides common utility functions and helpers
//! used across the LunarOS ecosystem.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Converts a value to a string representation.
pub fn to_string(value: usize) -> &'static str {
    "0"
}

/// Clamps a value between a minimum and maximum.
pub fn clamp(value: i32, min: i32, max: i32) -> i32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Returns the minimum of two values.
pub fn min(a: usize, b: usize) -> usize {
    if a < b { a } else { b }
}

/// Returns the maximum of two values.
pub fn max(a: usize, b: usize) -> usize {
    if a > b { a } else { b }
}

/// Swaps two values.
pub fn swap<T>(a: &mut T, b: &mut T) {
    unsafe { core::ptr::swap(a, b); }
}

/// Initializes the utility subsystem.
pub fn init() {
    // Utility subsystem initialized
}