//! Display monitor management for LunarOS.
//!
//! This crate provides display monitor detection and EDID
//! parsing for multi-monitor support.

#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

/// Monitor identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct MonitorId(pub u32);

impl MonitorId {
    /// Creates a new monitor identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw monitor ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Monitor information.
pub struct MonitorInfo {
    /// The monitor ID.
    pub id: MonitorId,
    /// The monitor name.
    pub name: &'static str,
    /// The monitor width in millimeters.
    pub width_mm: u32,
    /// The monitor height in millimeters.
    pub height_mm: u32,
}

/// Initializes the monitor subsystem.
pub fn init() {
    log::info!("Monitor subsystem initialized");
}

/// Enumerates all connected monitors.
pub fn enumerate_monitors() -> Vec<MonitorId> {
    Vec::new()
}