//! System registry for LunarOS.
//!
//! This crate provides a system registry for storing
//! configuration settings and system parameters.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Registry key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct RegistryKey(pub u32);

impl RegistryKey {
    /// Creates a new registry key.
    pub const fn new(key: u32) -> Self {
        Self(key)
    }

    /// Returns the raw key value.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Initializes the registry.
pub fn init() {
    log::info!("Registry initialized");
}