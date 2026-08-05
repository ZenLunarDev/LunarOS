//! Time and clock management for LunarOS.
//!
//! This crate provides time and clock management including
//! RTC access, high-resolution timers, and time formatting.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Timestamp in microseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Timestamp(pub u64);

impl Timestamp {
    /// Creates a new timestamp.
    pub const fn new(us: u64) -> Self {
        Self(us)
    }

    /// Returns the raw timestamp value.
    pub const fn as_usize(&self) -> u64 {
        self.0
    }
}

/// Initializes the time subsystem.
pub fn init() {
    log::info!("Time subsystem initialized");
}

/// Returns the current timestamp.
pub fn now() -> Timestamp {
    Timestamp::new(0)
}