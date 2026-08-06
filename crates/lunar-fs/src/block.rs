//! Block device abstraction for LunarFS.
//!
//! This module provides block-level operations for storage devices.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use alloc::vec::Vec;

use crate::Superblock;

/// Block device operations.
pub trait BlockDevice {
    /// Reads a block from the device.
    fn read_block(&self, block_num: u64, buffer: &mut [u8]) -> Result<(), ()>;

    /// Writes a block to the device.
    fn write_block(&self, block_num: u64, buffer: &[u8]) -> Result<(), ()>;

    /// Flushes any pending writes.
    fn flush(&self) -> Result<(), ()>;

    /// Returns the block size.
    fn block_size(&self) -> u32;

    /// Returns the total number of blocks.
    fn total_blocks(&self) -> u64;
}

/// Block manager.
pub struct BlockManager {
    /// The block size.
    pub block_size: u32,
    /// The total number of blocks.
    pub total_blocks: u64,
    /// The free block bitmap.
    pub free_bitmap: Vec<u8>,
}

impl BlockManager {
    /// Creates a new block manager.
    pub const fn new(block_size: u32, total_blocks: u64) -> Self {
        Self {
            block_size,
            total_blocks,
            free_bitmap: Vec::new(),
        }
    }

    /// Initializes the block manager.
    pub fn init(&mut self) {
        let bitmap_size = ((self.total_blocks + 7) / 8) as usize;
        self.free_bitmap.resize(bitmap_size, 0xFF);
        log::info!("Block manager initialized: {} blocks of {} bytes", self.total_blocks, self.block_size);
    }

    /// Allocates a block.
    pub fn alloc(&mut self) -> Result<u64, ()> {
        for byte_idx in 0..self.free_bitmap.len() {
            let byte = &mut self.free_bitmap[byte_idx];
            if *byte != 0 {
                for bit_idx in 0..8 {
                    if (*byte & (1 << bit_idx)) != 0 {
                        *byte &= !(1 << bit_idx);
                        let block_num = (byte_idx * 8 + bit_idx) as u64;
                        log::debug!("Allocated block {}", block_num);
                        return Ok(block_num);
                    }
                }
            }
        }
        log::warn!("No free blocks");
        Err(())
    }

    /// Frees a block.
    pub fn free(&mut self, block_num: u64) -> Result<(), ()> {
        let block_num = block_num as usize;
        let byte_idx = block_num / 8;
        let bit_idx = block_num % 8;

        if byte_idx < self.free_bitmap.len() {
            self.free_bitmap[byte_idx] |= 1 << bit_idx;
            log::debug!("Freed block {}", block_num);
            Ok(())
        } else {
            Err(())
        }
    }
}
