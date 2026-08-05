//! Audio subsystem for LunarOS.
//!
//! This crate provides audio support including PCM playback,
//! audio mixing, and device enumeration.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

/// Audio device identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct AudioDeviceId(pub u32);

impl AudioDeviceId {
    /// Creates a new audio device identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw device ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Audio format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    /// PCM signed 8-bit.
    PcmS8,
    /// PCM unsigned 8-bit.
    PcmU8,
    /// PCM signed 16-bit little-endian.
    PcmS16Le,
    /// PCM signed 16-bit big-endian.
    PcmS16Be,
    /// PCM signed 32-bit little-endian.
    PcmS32Le,
}

/// Initializes the audio subsystem.
pub fn init() {
    log::info!("Audio subsystem initialized");
}

/// Enumerates audio devices.
pub fn enumerate_devices() -> Vec<AudioDeviceId> {
    Vec::new()
}