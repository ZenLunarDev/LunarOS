//! LunarOS Memory Manager
//!
//! The memory manager provides virtual and physical memory management
//! for LunarOS. It includes:
//! - Physical Memory Manager (PMM) with buddy allocator
//! - Virtual Memory Manager (VMM) with page table management
//! - Slab allocator for kernel object caching
//! - Page cache for file system buffering
//! - NUMA-aware memory allocation
//!
//! # Architecture
//!
//! The memory manager is structured as follows:
//!
//! 1. **Physical Memory Manager** — Manages physical memory frames
//!    using a buddy allocator for efficient allocation and coalescing.
//!
//! 2. **Virtual Memory Manager** — Manages virtual address spaces
//!    with multi-level page tables. Supports mmap, munmap, and
//!    address space isolation.
//!
//! 3. **Slab Allocator** — Provides caches for frequently allocated
//!    kernel objects (task structures, inode objects, etc.).
//!
//! 4. **Page Cache** — Caches file system pages in memory for
//!    faster access and write-back buffering.
//!
//! # Safety
//!
//! All memory management operations must ensure that:
//! - Physical addresses are valid and mapped
//! - Virtual addresses are properly aligned
//! - Page table entries have correct permissions
//! - No memory leaks occur during allocation/deallocation

#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

/// Page size in bytes (4 KiB).
pub const PAGE_SIZE: usize = 4096;

/// Page size shift for address calculations.
pub const PAGE_SIZE_SHIFT: usize = 12;

/// Converts a size to the number of pages required.
#[inline(always)]
pub fn size_to_pages(size: usize) -> usize {
    (size + PAGE_SIZE - 1) >> PAGE_SIZE_SHIFT
}

/// Rounds a size up to the nearest page boundary.
#[inline(always)]
pub fn round_up_to_page(size: usize) -> usize {
    (size + PAGE_SIZE - 1) & !(PAGE_SIZE - 1)
}

/// Rounds a size down to the nearest page boundary.
#[inline(always)]
pub fn round_down_to_page(size: usize) -> usize {
    size & !(PAGE_SIZE - 1)
}

/// Checks if an address is page-aligned.
#[inline(always)]
pub fn is_page_aligned(addr: usize) -> bool {
    addr & (PAGE_SIZE - 1) == 0
}

/// Aligns an address up to the nearest page boundary.
#[inline(always)]
pub fn align_up(addr: usize) -> usize {
    (addr + PAGE_SIZE - 1) & !(PAGE_SIZE - 1)
}

/// Aligns an address down to the nearest page boundary.
#[inline(always)]
pub fn align_down(addr: usize) -> usize {
    addr & !(PAGE_SIZE - 1)
}

pub mod pmm;
pub mod vmm;
pub mod slab;
pub mod buddy;
pub mod page_cache;
pub mod numa;

/// Physical frame number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct PhysFrame(pub usize);

impl PhysFrame {
    /// Creates a new physical frame number.
    pub const fn new(frame: usize) -> Self {
        Self(frame)
    }

    /// Returns the raw frame number.
    pub const fn as_usize(&self) -> usize {
        self.0
    }

    /// Returns the physical address of this frame.
    pub const fn address(&self) -> usize {
        self.0 << PAGE_SIZE_SHIFT
    }
}

/// Virtual page number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct VirtPage(pub usize);

impl VirtPage {
    /// Creates a new virtual page number.
    pub const fn new(page: usize) -> Self {
        Self(page)
    }

    /// Returns the raw page number.
    pub const fn as_usize(&self) -> usize {
        self.0
    }

    /// Returns the virtual address of this page.
    pub const fn address(&self) -> usize {
        self.0 << PAGE_SIZE_SHIFT
    }
}

/// Page table entry flags.
bitflags::bitflags! {
    /// Flags for page table entries.
    pub struct PageFlags: usize {
        /// Present bit.
        const PRESENT = 1 << 0;
        /// Read/write bit.
        const WRITABLE = 1 << 1;
        /// User/supervisor bit.
        const USER = 1 << 2;
        /// Write-through bit.
        const WRITE_THROUGH = 1 << 3;
        /// Cache disable bit.
        const NO_CACHE = 1 << 4;
        /// Accessed bit.
        const ACCESSED = 1 << 5;
        /// Dirty bit.
        const DIRTY = 1 << 6;
        /// Huge page bit.
        const HUGE = 1 << 7;
        /// Global bit.
        const GLOBAL = 1 << 8;
        /// No execute bit.
        const NO_EXECUTE = 1 << 63;
    }
}

/// Initializes the memory manager.
pub fn init() {
    log::info!("Memory manager initialized");
}

/// Allocates a single physical frame.
pub fn alloc_frame() -> Result<PhysFrame, ()> {
    log::debug!("Allocating physical frame");
    Err(())
}

/// Frees a physical frame.
pub fn free_frame(frame: PhysFrame) -> Result<(), ()> {
    log::debug!("Freeing physical frame {}", frame.as_usize());
    Ok(())
}

/// Maps a virtual page to a physical frame.
pub fn map_page(
    virt: VirtPage,
    phys: PhysFrame,
    flags: PageFlags,
) -> Result<(), ()> {
    log::debug!("Mapping page 0x{:x} -> frame {}", virt.address(), phys.as_usize());
    Ok(())
}

/// Unmaps a virtual page.
pub fn unmap_page(virt: VirtPage) -> Result<(), ()> {
    log::debug!("Unmapping page 0x{:x}", virt.address());
    Ok(())
}