//! Service manager for LunarOS.
//!
//! This crate provides the service manager for managing
//! system and user services with lifecycle management.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Service identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct ServiceId(pub u32);

impl ServiceId {
    /// Creates a new service identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw service ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Service state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    /// The service is stopped.
    Stopped,
    /// The service is starting.
    Starting,
    /// The service is running.
    Running,
    /// The service is stopping.
    Stopping,
    /// The service has failed.
    Failed,
}

/// Initializes the service manager.
pub fn init() {
    log::info!("Service manager initialized");
}

/// Starts a service.
pub fn start_service(id: ServiceId) -> Result<(), ()> {
    log::debug!("Starting service {}", id.as_u32());
    Err(())
}

/// Stops a service.
pub fn stop_service(id: ServiceId) -> Result<(), ()> {
    log::debug!("Stopping service {}", id.as_u32());
    Err(())
}