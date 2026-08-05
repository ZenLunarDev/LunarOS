//! GPU abstraction and driver framework for LunarOS.
//!
//! This crate provides GPU abstraction and driver framework
//! for LunarOS. It handles GPU device discovery, driver
//! loading, and GPU command submission.

#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

/// GPU device identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct GpuDeviceId(pub u32);

impl GpuDeviceId {
    /// Creates a new GPU device identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw device ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// GPU driver trait.
pub trait GpuDriver {
    /// Returns the GPU device ID.
    fn device_id(&self) -> GpuDeviceId;

    /// Initializes the GPU driver.
    fn init(&mut self) -> Result<(), ()>;

    /// Submits a command buffer to the GPU.
    fn submit_command_buffer(&self, buffer: &[u8]) -> Result<(), ()>;
}

/// Initializes the GPU subsystem.
pub fn init() {
    log::info!("GPU subsystem initialized");
}

/// Enumerates all GPU devices.
pub fn enumerate_devices() -> Vec<GpuDeviceId> {
    Vec::new()
}