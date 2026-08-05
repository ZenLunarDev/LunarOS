//! Device model, device tree, and hotplug support for LunarOS.
//!
//! This crate provides the device model for LunarOS. It manages
//! device enumeration, device tree representation, and hotplug
//! event handling.
//!
//! # Design
//!
//! The device model is based on a device tree structure where
//! each device is represented by a node in the tree. Devices
//! can be added or removed dynamically (hotplug), and the
//! kernel notifies registered drivers of these events.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Device identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct DeviceId(pub u32);

impl DeviceId {
    /// Creates a new device identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw device ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Device event type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceEvent {
    /// A device was added.
    Added,
    /// A device was removed.
    Removed,
    /// A device was changed.
    Changed,
}

/// Device node in the device tree.
pub struct DeviceNode {
    /// The device ID.
    pub id: DeviceId,
    /// The parent device ID.
    pub parent: Option<DeviceId>,
    /// The device name.
    pub name: &'static str,
    /// The device type.
    pub device_type: &'static str,
}

/// Initializes the device subsystem.
pub fn init() {
    log::info!("Device subsystem initialized");
}

/// Registers a device event handler.
pub fn register_handler(
    event: DeviceEvent,
    handler: fn(DeviceId),
) -> Result<(), ()> {
    log::debug!("Registered handler for device event");
    Ok(())
}