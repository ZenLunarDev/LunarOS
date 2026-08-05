//! Physical Memory Manager.
//!
//! The PMM manages physical memory frames using a buddy allocator.
//! It provides functions for allocating and freeing physical frames,
//! as well as memory region management.

use alloc::vec::Vec;
use core::fmt;

/// Physical memory region descriptor.
#[derive(Debug, Clone, Copy)]
pub struct PhysMemRegion {
    /// The base address of the region.
    pub base: usize,
    /// The size of the region in bytes.
    pub size: usize,
    /// Whether the region is usable.
    pub usable: bool,
}

/// The buddy allocator for physical frames.
pub struct BuddyAllocator {
    /// The base physical address.
    pub base: usize,
    /// The total size of the memory pool.
    pub size: usize,
    /// The order of the allocator (max order).
    pub max_order: usize,
    /// Free lists for each order.
    pub free_lists: Vec<Vec<usize>>,
}

impl BuddyAllocator {
    /// Creates a new buddy allocator.
    pub const fn new(base: usize, size: usize, max_order: usize) -> Self {
        Self {
            base,
            size,
            max_order,
            free_lists: Vec::new(),
        }
    }

    /// Initializes the buddy allocator with the given memory regions.
    pub fn init(&mut self, regions: &[PhysMemRegion]) {
        log::info!("Buddy allocator initialized");
    }

    /// Allocates a physical frame.
    pub fn alloc(&mut self) -> Result<usize, ()> {
        log::debug!("Allocating physical frame");
        Err(())
    }

    /// Allocates a contiguous range of physical frames.
    pub fn alloc_range(&mut self, order: usize) -> Result<usize, ()> {
        log::debug!("Allocating physical frames at order {}", order);
        Err(())
    }

    /// Frees a physical frame.
    pub fn free(&mut self, addr: usize) -> Result<(), ()> {
        log::debug!("Freeing physical frame at 0x{:x}", addr);
        Ok(())
    }

    /// Frees a contiguous range of physical frames.
    pub fn free_range(&mut self, addr: usize, order: usize) -> Result<(), ()> {
        log::debug!("Freeing physical frames at 0x{:x}, order {}", addr, order);
        Ok(())
    }
}