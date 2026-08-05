//! Application framework for LunarOS.
//!
//! This crate provides the application framework with
//! lifecycle management, window creation, and event handling.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Application handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct AppHandle(pub u32);

impl AppHandle {
    /// Creates a new application handle.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw application handle.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Application metadata.
pub struct AppMetadata {
    /// The application name.
    pub name: &'static str,
    /// The application version.
    pub version: &'static str,
    /// The application entry point.
    pub entry_point: extern "C" fn(),
}

/// Initializes the application framework.
pub fn init() {
    log::info!("Application framework initialized");
}

/// Registers an application.
pub fn register_app(metadata: &AppMetadata) -> Result<AppHandle, ()> {
    log::debug!("Registering application: {}", metadata.name);
    Ok(AppHandle::new(0))
}