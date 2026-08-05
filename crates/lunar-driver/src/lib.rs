//! Modular driver framework and driver loading system for LunarOS.
//!
//! This crate provides the driver framework for LunarOS. It handles
//! driver registration, loading, unloading, and lifecycle management.
//!
//! # Design
//!
//! Drivers are loaded as modules into the kernel. Each driver
//! registers itself with the device framework for specific device
//! types. The framework handles device discovery, driver binding,
//! and lifecycle management.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Driver handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct DriverHandle(pub usize);

impl DriverHandle {
    /// Creates a new driver handle.
    pub const fn new(handle: usize) -> Self {
        Self(handle)
    }
}

/// Driver registration information.
pub struct DriverRegistration {
    /// The driver name.
    pub name: &'static str,
    /// The driver version.
    pub version: u32,
    /// The device types this driver supports.
    pub device_types: &'static [u32],
}

/// Initializes the driver framework.
pub fn init() {
    log::info!("Driver framework initialized");
}

/// Registers a driver.
pub fn register_driver(reg: &DriverRegistration) -> Result<DriverHandle, ()> {
    log::debug!("Registering driver: {}", reg.name);
    Ok(DriverHandle::new(0))
}

/// Unregisters a driver.
pub fn unregister_driver(handle: DriverHandle) -> Result<(), ()> {
    log::debug!("Unregistering driver handle {}", handle.0);
    Ok(())
}