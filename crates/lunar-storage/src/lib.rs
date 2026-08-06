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

/// Storage device type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageDeviceType {
    /// AHCI SATA device.
    Ahci,
    /// NVMe device.
    Nvme,
    /// VirtIO block device.
    VirtioBlk,
    /// Unknown device type.
    Unknown,
}

/// Storage device information.
#[derive(Debug, Clone, Copy)]
pub struct StorageDeviceInfo {
    /// The device ID.
    pub device_id: BlockDeviceId,
    /// The device type.
    pub device_type: StorageDeviceType,
    /// The block size in bytes.
    pub block_size: usize,
    /// The number of blocks.
    pub block_count: usize,
    /// The total size in bytes.
    pub total_size: u64,
    /// Whether the device is removable.
    pub removable: bool,
    /// The device name.
    pub name: &'static str,
}

impl StorageDeviceInfo {
    /// Creates new storage device information.
    pub const fn new(
        device_id: BlockDeviceId,
        device_type: StorageDeviceType,
        block_size: usize,
        block_count: usize,
    ) -> Self {
        Self {
            device_id,
            device_type,
            block_size,
            block_count,
            total_size: (block_size * block_count) as u64,
            removable: false,
            name: "unknown",
        }
    }
}

/// Block device manager.
pub struct BlockDeviceManager {
    /// The registered block devices.
    pub devices: Vec<&'static dyn BlockDevice>,
    /// The next device ID to allocate.
    pub next_id: u32,
}

impl BlockDeviceManager {
    /// Creates a new block device manager.
    pub const fn new() -> Self {
        Self {
            devices: Vec::new(),
            next_id: 0,
        }
    }

    /// Registers a block device.
    pub fn register_device(&mut self, device: &'static dyn BlockDevice) -> BlockDeviceId {
        let id = BlockDeviceId::new(self.next_id);
        self.next_id += 1;
        self.devices.push(device);
        log::info!("Registered block device: {} (ID: {})", id.as_u32(), id.as_u32());
        id
    }

    /// Unregisters a block device.
    pub fn unregister_device(&mut self, id: BlockDeviceId) -> Option<&'static dyn BlockDevice> {
        if let Some(pos) = self.devices.iter().position(|d| d.device_id() == id) {
            let device = self.devices.remove(pos);
            log::info!("Unregistered block device: {}", id.as_u32());
            Some(device)
        } else {
            None
        }
    }

    /// Looks up a block device by ID.
    pub fn get_device(&self, id: BlockDeviceId) -> Option<&'static dyn BlockDevice> {
        self.devices.iter().find(|d| d.device_id() == id).copied()
    }

    /// Returns the number of registered devices.
    pub fn device_count(&self) -> usize {
        self.devices.len()
    }
}

impl Default for BlockDeviceManager {
    fn default() -> Self {
        Self::new()
    }
}

/// The global block device manager.
static mut BLOCK_DEVICE_MANAGER: BlockDeviceManager = BlockDeviceManager::new();

/// Initializes the storage subsystem.
pub fn init() {
    log::info!("Storage subsystem initialized");
}

/// Registers a block device.
pub fn register_device(device: &'static dyn BlockDevice) -> BlockDeviceId {
    unsafe {
        BLOCK_DEVICE_MANAGER.register_device(device)
    }
}

/// Unregisters a block device.
pub fn unregister_device(id: BlockDeviceId) -> Option<&'static dyn BlockDevice> {
    unsafe {
        BLOCK_DEVICE_MANAGER.unregister_device(id)
    }
}

/// Looks up a block device by ID.
pub fn get_device(id: BlockDeviceId) -> Option<&'static dyn BlockDevice> {
    unsafe {
        BLOCK_DEVICE_MANAGER.get_device(id)
    }
}

/// Enumerates all block devices.
pub fn enumerate_devices() -> Vec<BlockDeviceId> {
    unsafe {
        BLOCK_DEVICE_MANAGER.devices.iter().map(|d| d.device_id()).collect()
    }
}
