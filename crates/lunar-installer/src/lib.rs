//! System installer for LunarOS.
//!
//! This crate provides the system installer with disk
//! partitioning, formatting, and installation support.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Installation target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallTarget {
    /// Install to a disk device.
    Disk(&'static str),
    /// Install to a partition.
    Partition(&'static str),
}

/// Partition type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionType {
    /// EFI System Partition.
    Esp,
    /// Linux swap partition.
    Swap,
    /// Linux filesystem partition.
    Linux,
    /// Extended partition.
    Extended,
}

/// Initializes the installer.
pub fn init() {
    log::info!("Installer initialized");
}

/// Installs LunarOS to the specified target.
pub fn install(target: &InstallTarget) -> Result<(), ()> {
    log::debug!("Installing to target");
    Err(())
}