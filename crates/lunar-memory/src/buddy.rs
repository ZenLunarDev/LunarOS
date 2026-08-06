//! Buddy allocator implementation.
//!
//! The buddy allocator is a memory allocation algorithm that divides
//! memory into partitions of power-of-two sizes. When a block is
//! freed, it is coalesced with its "buddy" if the buddy is also free.

use alloc::vec::Vec;
use core::fmt;

/// The buddy allocator.
pub struct BuddyAllocator {
    /// The base address of the managed memory.
    pub base: usize,
    /// The total size of the managed memory.
    pub size: usize,
    /// The maximum allocation order.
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

    /// Initializes the buddy allocator.
    pub fn init(&mut self) {
        log::info!("Buddy allocator initialized at 0x{:x}, size: 0x{:x}, max_order: {}", self.base, self.size, self.max_order);

        // Initialize free lists
        self.free_lists.clear();
        self.free_lists.resize(self.max_order + 1, Vec::new());

        // Add the entire memory range to the highest order free list
        if self.size > 0 {
            let max_order = self.max_order;
            self.free_lists[max_order].push(self.base);
            log::debug!("Added 0x{:x} to free list at order {}", self.base, max_order);
        }
    }

    /// Allocates a block of the given order.
    ///
    /// The order specifies the power of two size of the block.
    /// Order 0 = 2^0 bytes (1 byte), order 12 = 2^12 bytes (4 KiB page).
    pub fn alloc(&mut self, order: usize) -> Result<usize, ()> {
        if order > self.max_order {
            return Err(());
        }

        // Find the smallest order >= requested order that has free blocks
        let mut current_order = order;
        while current_order <= self.max_order && self.free_lists[current_order].is_empty() {
            current_order += 1;
        }

        if current_order > self.max_order {
            log::warn!("Buddy allocator: out of memory for order {}", order);
            return Err(());
        }

        // Pop a block from the free list
        let addr = self.free_lists[current_order].pop().unwrap();

        // Split blocks down to the requested order
        while current_order > order {
            current_order -= 1;
            let buddy = addr ^ (1 << current_order);
            self.free_lists[current_order].push(buddy);
            log::trace!("Split 0x{:x} at order {}, buddy: 0x{:x}", addr, current_order + 1, buddy);
        }

        log::trace!("Allocated 0x{:x} at order {}", addr, order);
        Ok(addr)
    }

    /// Frees a block of the given order.
    ///
    /// The block is coalesced with its buddy if the buddy is also free.
    pub fn free(&mut self, addr: usize, order: usize) -> Result<(), ()> {
        if order > self.max_order {
            return Err(());
        }

        // Try to coalesce with buddy
        let mut current_addr = addr;
        let mut current_order = order;

        while current_order < self.max_order {
            let buddy = current_addr ^ (1 << current_order);

            // Check if buddy is in the free list for this order
            if let Some(pos) = self.free_lists[current_order].iter().position(|&x| x == buddy) {
                self.free_lists[current_order].remove(pos);
                current_addr = core::cmp::min(current_addr, buddy);
                current_order += 1;
                log::trace!("Coalesced 0x{:x} with buddy 0x{:x} at order {}", addr, buddy, current_order - 1);
            } else {
                break;
            }
        }

        self.free_lists[current_order].push(current_addr);
        log::trace!("Freed 0x{:x} at order {}", addr, order);
        Ok(())
    }

    /// Returns the buddy address for the given address and order.
    #[inline(always)]
    pub fn buddy(addr: usize, order: usize) -> usize {
        addr ^ (1 << order)
    }

    /// Returns the total number of free blocks.
    pub fn free_count(&self) -> usize {
        self.free_lists.iter().map(|list| list.len()).sum()
    }

    /// Returns the total amount of free memory in bytes.
    pub fn free_memory(&self) -> usize {
        self.free_lists
            .iter()
            .enumerate()
            .map(|(order, list)| list.len() * (1 << order))
            .sum()
    }
}
