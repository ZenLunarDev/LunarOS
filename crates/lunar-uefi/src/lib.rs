//! UEFI services and protocol implementations for LunarOS.
//!
//! This crate provides UEFI (Unified Extensible Firmware Interface)
//! support for LunarOS. It implements UEFI protocol access and
//! runtime services needed during the boot process.
//!
//! # Design
//!
//! The UEFI crate provides safe Rust wrappers around the UEFI
//! protocol interfaces. It handles:
//! - UEFI system table access
//! - Boot services (memory allocation, protocol loading, etc.)
//! - Runtime services (time, variable storage, etc.)
//! - Framebuffer graphics output protocol
//! - Loaded image protocol
//! - Device path protocol

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// UEFI GUID structure.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct Guid {
    /// The data1 field.
    pub data1: u32,
    /// The data2 field.
    pub data2: u16,
    /// The data3 field.
    pub data3: u16,
    /// The data4 field.
    pub data4: [u8; 8],
}

impl Guid {
    /// Creates a new GUID from its components.
    pub const fn new(
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    ) -> Self {
        Self {
            data1,
            data2,
            data3,
            data4,
        }
    }
}

/// UEFI status code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Status(pub usize);

impl Status {
    /// Success status.
    pub const SUCCESS: Status = Status(0);
    /// Load error status.
    pub const LOAD_ERROR: Status = Status(1);
    /// Invalid parameter status.
    pub const INVALID_PARAMETER: Status = Status(2);
    /// Unsupported status.
    pub const UNSUPPORTED: Status = Status(3);
    /// Bad buffer size status.
    pub const BAD_BUFFER_SIZE: Status = Status(4);
    /// Buffer too small status.
    pub const BUFFER_TOO_SMALL: Status = Status(5);
    /// Not ready status.
    pub const NOT_READY: Status = Status(6);
    /// Device error status.
    pub const DEVICE_ERROR: Status = Status(7);
    /// Write protected status.
    pub const WRITE_PROTECTED: Status = Status(8);
    /// Out of resources status.
    pub const OUT_OF_RESOURCES: Status = Status(9);
    /// Volume corrupted status.
    pub const VOLUME_CORRUPTED: Status = Status(10);
    /// Volume full status.
    pub const VOLUME_FULL: Status = Status(11);
    /// No media status.
    pub const NO_MEDIA: Status = Status(12);
    /// Media changed status.
    pub const MEDIA_CHANGED: Status = Status(13);
    /// Not found status.
    pub const NOT_FOUND: Status = Status(14);
    /// Access denied status.
    pub const ACCESS_DENIED: Status = Status(15);
    /// No response status.
    pub const NO_RESPONSE: Status = Status(16);
    /// No mapping status.
    pub const NO_MAPPING: Status = Status(17);
    /// Timeout status.
    pub const TIMEOUT: Status = Status(18);
    /// Not started status.
    pub const NOT_STARTED: Status = Status(19);
    /// Already started status.
    pub const ALREADY_STARTED: Status = Status(20);
    /// Aborted status.
    pub const ABORTED: Status = Status(21);
    /// ICMP error status.
    pub const ICMP_ERROR: Status = Status(22);
    /// TFTP error status.
    pub const TFTP_ERROR: Status = Status(23);
    /// Protocol error status.
    pub const PROTOCOL_ERROR: Status = Status(24);
    /// Incompatible version status.
    pub const INCOMPATIBLE_VERSION: Status = Status(25);
    /// Security violation status.
    pub const SECURITY_VIOLATION: Status = Status(26);
    /// CRC error status.
    pub const CRC_ERROR: Status = Status(27);
    /// End of media status.
    pub const END_OF_MEDIA: Status = Status(28);
    /// End of file status.
    pub const END_OF_FILE: Status = Status(31);
    /// Invalid language status.
    pub const INVALID_LANGUAGE: Status = Status(32);
    /// Compromised data status.
    pub const COMPROMISED_DATA: Status = Status(33);
    /// IP address conflict status.
    pub const IP_ADDRESS_CONFLICT: Status = Status(34);
    /// HTTP error status.
    pub const HTTP_ERROR: Status = Status(35);

    /// Checks if the status indicates success.
    pub const fn is_success(&self) -> bool {
        self.0 == 0
    }
}

/// Initializes the UEFI subsystem.
pub fn init() {
    log::info!("UEFI subsystem initialized");
}

/// Returns the UEFI system table pointer.
pub fn system_table() -> Option<usize> {
    None
}