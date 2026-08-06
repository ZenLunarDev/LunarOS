//! Inode management for LunarFS.
//!
//! This module provides inode allocation, deallocation, and management
//! for the LunarFS filesystem.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use alloc::vec::Vec;

use crate::{Inode, InodeNumber, Superblock};

/// Inode table.
pub struct InodeTable {
    /// The superblock.
    pub superblock: Superblock,
    /// The inode bitmap (1 bit per inode, 1 = used).
    pub bitmap: Vec<u8>,
    /// The inode cache.
    pub cache: Vec<Inode>,
}

impl InodeTable {
    /// Creates a new inode table.
    pub const fn new(superblock: Superblock) -> Self {
        Self {
            superblock,
            bitmap: Vec::new(),
            cache: Vec::new(),
        }
    }

    /// Initializes the inode table.
    pub fn init(&mut self) {
        let inode_count = self.superblock.inode_count as usize;
        let bitmap_size = (inode_count + 7) / 8;
        self.bitmap.resize(bitmap_size, 0);
        log::info!("Inode table initialized with {} inodes", inode_count);
    }

    /// Allocates a new inode.
    pub fn alloc(&mut self) -> Result<InodeNumber, ()> {
        for byte_idx in 0..self.bitmap.len() {
            let byte = &mut self.bitmap[byte_idx];
            if *byte != 0xFF {
                for bit_idx in 0..8 {
                    if (*byte & (1 << bit_idx)) == 0 {
                        *byte |= 1 << bit_idx;
                        let inode_num = (byte_idx * 8 + bit_idx) as u64;
                        let inode = Inode::new();
                        self.cache.push(inode);
                        log::debug!("Allocated inode {}", inode_num);
                        return Ok(InodeNumber::new(inode_num));
                    }
                }
            }
        }
        log::warn!("No free inodes");
        Err(())
    }

    /// Frees an inode.
    pub fn free(&mut self, inode: InodeNumber) -> Result<(), ()> {
        let inode_num = inode.as_u64() as usize;
        let byte_idx = inode_num / 8;
        let bit_idx = inode_num % 8;

        if byte_idx < self.bitmap.len() {
            self.bitmap[byte_idx] &= !(1 << bit_idx);
            log::debug!("Freed inode {}", inode_num);
            Ok(())
        } else {
            Err(())
        }
    }

    /// Gets an inode by number.
    pub fn get(&self, inode: InodeNumber) -> Option<&Inode> {
        let inode_num = inode.as_u64() as usize;
        self.cache.get(inode_num)
    }

    /// Gets an inode by number (mutable).
    pub fn get_mut(&mut self, inode: InodeNumber) -> Option<&mut Inode> {
        let inode_num = inode.as_u64() as usize;
        self.cache.get_mut(inode_num)
    }
}
