//! Storage abstraction layer for LunarOS.
//!
//! This crate provides a unified storage abstraction layer that
//! supports multiple storage protocols:
//! - AHCI (Advanced Host Controller Interface) for SATA
//! - NVMe (NVM Express) for SSDs
//! - VirtIO-blk for virtualized storage
//!
//! # Design
//!
//! The storage layer provides a common interface for block device
//! access regardless of the underlying protocol. Each protocol
//! driver implements the `BlockDevice` trait, which provides
//! standard read/write operations.

#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

/// Block device identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct BlockDeviceId(pub u32);

impl BlockDeviceId {
    /// Creates a new block device identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw device ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Block device trait.
pub trait BlockDevice {
    /// Returns the device ID.
    fn device_id(&self) -> BlockDeviceId;

    /// Returns the block size in bytes.
    fn block_size(&self) -> usize;

    /// Returns the number of blocks.
    fn block_count(&self) -> usize;

    /// Reads blocks from the device.
    fn read_blocks(&self, lba: u64, count: usize, buffer: &mut [u8]) -> Result<(), ()>;

    /// Writes blocks to the device.
    fn write_blocks(&self, lba: u64, count: usize, buffer: &[u8]) -> Result<(), ()>;

    /// Flushes pending writes to the device.
    fn flush(&self) -> Result<(), ()>;
}

/// Initializes the storage subsystem.
pub fn init() {
    log::info!("Storage subsystem initialized");
}

/// Enumerates all block devices.
pub fn enumerate_devices() -> Vec<BlockDeviceId> {
    Vec::new()
}

/// Looks up a block device by ID.
pub fn get_device(id: BlockDeviceId) -> Option<&'static dyn BlockDevice> {
    None
}