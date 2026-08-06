//! Physical Memory Manager.
//!
//! The PMM manages physical memory frames using a buddy allocator.
//! It provides functions for allocating and freeing physical frames,
//! as well as memory region management.

use alloc::vec::Vec;
use core::fmt;

use crate::buddy::BuddyAllocator;
use crate::PAGE_SIZE;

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

/// The physical memory manager.
pub struct PhysicalMemoryManager {
    /// The buddy allocator.
    pub buddy: BuddyAllocator,
    /// The memory regions.
    pub regions: Vec<PhysMemRegion>,
    /// The total amount of usable memory.
    pub total_memory: usize,
    /// The amount of used memory.
    pub used_memory: usize,
}

impl PhysicalMemoryManager {
    /// Creates a new physical memory manager.
    pub fn new() -> Self {
        Self {
            buddy: BuddyAllocator::new(0, 0, 20),
            regions: Vec::new(),
            total_memory: 0,
            used_memory: 0,
        }
    }

    /// Initializes the physical memory manager with the given memory regions.
    pub fn init(&mut self, regions: &[PhysMemRegion]) {
        log::info!("Initializing physical memory manager");

        // Calculate usable memory and find the base/end
        let mut min_base = usize::MAX;
        let mut max_end = 0usize;
        let mut usable_size = 0;

        for region in regions {
            if region.usable {
                min_base = core::cmp::min(min_base, region.base);
                max_end = core::cmp::max(max_end, region.base + region.size);
                usable_size += region.size;
            }
        }

        // Calculate the max order needed
        let total_size = max_end - min_base;
        let max_order = total_size.trailing_zeros() as usize;

        // Initialize the buddy allocator
        self.buddy = BuddyAllocator::new(min_base, total_size, max_order.min(20));
        self.buddy.init();

        // Add usable regions to the buddy allocator
        for region in regions {
            if region.usable {
                let order = region.size.trailing_zeros() as usize;
                self.buddy.free(region.base, order.min(max_order));
            }
        }

        self.total_memory = usable_size;
        self.used_memory = 0;

        log::info!("PMM initialized: {} usable bytes, max order: {}", usable_size, max_order);
    }

    /// Allocates a single physical frame.
    pub fn alloc_frame(&mut self) -> Result<usize, ()> {
        let addr = self.buddy.alloc(PAGE_SIZE.trailing_zeros() as usize)?;
        self.used_memory += PAGE_SIZE;
        Ok(addr)
    }

    /// Frees a physical frame.
    pub fn free_frame(&mut self, addr: usize) -> Result<(), ()> {
        let order = PAGE_SIZE.trailing_zeros() as usize;
        self.buddy.free(addr, order)?;
        self.used_memory = self.used_memory.saturating_sub(PAGE_SIZE);
        Ok(())
    }

    /// Allocates contiguous physical frames.
    ///
    /// The `count` parameter specifies the number of frames to allocate.
    pub fn alloc_frames(&mut self, count: usize) -> Result<usize, ()> {
        let size = count * PAGE_SIZE;
        let order = size.next_power_of_two().trailing_zeros() as usize;
        let addr = self.buddy.alloc(order)?;
        self.used_memory += size;
        Ok(addr)
    }

    /// Frees contiguous physical frames.
    pub fn free_frames(&mut self, addr: usize, count: usize) -> Result<(), ()> {
        let size = count * PAGE_SIZE;
        let order = size.next_power_of_two().trailing_zeros() as usize;
        self.buddy.free(addr, order)?;
        self.used_memory = self.used_memory.saturating_sub(size);
        Ok(())
    }

    /// Returns the amount of free memory.
    pub fn free_memory(&self) -> usize {
        self.total_memory - self.used_memory
    }
}

impl Default for PhysicalMemoryManager {
    fn default() -> Self {
        Self::new()
    }
}
