//! Driver framework module.
//!
//! This module provides the driver framework for LunarOS. It supports:
//! - Modular driver loading and unloading
//! - Device enumeration and hotplug
//! - Driver registration and matching
//! - Device tree integration
//!
//! # Design
//!
//! Drivers are loaded as modules into the kernel. Each driver
//! registers itself with the device framework for specific device
//! types. The framework handles device discovery, driver binding,
//! and lifecycle management.

use core::fmt;

/// Device type identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct DeviceType(pub u32);

impl DeviceType {
    /// Creates a new device type identifier.
    pub const fn new(ty: u32) -> Self {
        Self(ty)
    }

    /// Returns the raw device type.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Device handle.
#[derive(Debug, Clone, Copy)]
pub struct DeviceHandle(pub usize);

impl DeviceHandle {
    /// Creates a new device handle.
    pub const fn new(handle: usize) -> Self {
        Self(handle)
    }
}

/// Driver registration information.
pub struct DriverInfo {
    /// The driver name.
    pub name: &'static str,
    /// The device types this driver supports.
    pub device_types: &'static [DeviceType],
    /// The driver version.
    pub version: u32,
}

/// Initializes the driver framework.
pub fn init() {
    log::info!("Driver framework initialized");
}

/// Registers a driver.
pub fn register_driver(info: &DriverInfo) -> Result<(), ()> {
    log::debug!("Registering driver: {}", info.name);
    Ok(())
}

/// Unregisters a driver.
pub fn unregister_driver(name: &str) -> Result<(), ()> {
    log::debug!("Unregistering driver: {}", name);
    Ok(())
}