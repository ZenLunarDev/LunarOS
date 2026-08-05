//! Capability-based permission system for LunarOS.
//!
//! This crate provides a capability-based permission system
//! for fine-grained access control.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Permission type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    /// Read permission.
    Read,
    /// Write permission.
    Write,
    /// Execute permission.
    Execute,
    /// Network access permission.
    Network,
    /// Device access permission.
    Device,
}

/// Permission set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionSet {
    /// The permissions bitmask.
    pub bits: u64,
}

impl PermissionSet {
    /// Creates an empty permission set.
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Checks if the permission set contains a permission.
    pub const fn contains(&self, permission: Permission) -> bool {
        self.bits & (1 << (permission as u64)) != 0
    }

    /// Adds a permission to the set.
    pub const fn add(&mut self, permission: Permission) {
        self.bits |= 1 << (permission as u64);
    }
}

/// Initializes the permission subsystem.
pub fn init() {
    log::info!("Permission subsystem initialized");
}