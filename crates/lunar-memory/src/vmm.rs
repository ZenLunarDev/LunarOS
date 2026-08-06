//! Virtual Memory Manager.
//!
//! The VMM manages virtual address spaces using multi-level page tables.
//! It provides functions for creating and managing address spaces,
//! mapping and unmapping pages, and handling page faults.

use core::fmt;

use crate::{align_down, align_up, PAGE_SIZE, PageFlags, VirtPage};

/// Page table entry.
#[derive(Debug, Clone, Copy)]
pub struct PageTableEntry {
    /// The raw entry value.
    pub raw: usize,
}

impl PageTableEntry {
    /// Creates a new page table entry.
    pub const fn new(raw: usize) -> Self {
        Self { raw }
    }

    /// Creates a new page table entry from a physical frame and flags.
    pub const fn new_from_frame(frame: usize, flags: PageFlags) -> Self {
        Self::new((frame << 12) | flags.bits())
    }

    /// Returns whether the entry is present.
    pub const fn present(&self) -> bool {
        self.raw & PageFlags::PRESENT.bits() != 0
    }

    /// Returns whether the entry is writable.
    pub const fn writable(&self) -> bool {
        self.raw & PageFlags::WRITABLE.bits() != 0
    }

    /// Returns whether the entry is user-accessible.
    pub const fn user(&self) -> bool {
        self.raw & PageFlags::USER.bits() != 0
    }

    /// Returns whether the entry is a huge page.
    pub const fn huge(&self) -> bool {
        self.raw & PageFlags::HUGE.bits() != 0
    }

    /// Returns the physical frame number.
    pub const fn frame_number(&self) -> usize {
        self.raw >> 12
    }

    /// Returns the physical address.
    pub const fn frame_address(&self) -> usize {
        self.frame_number() << 12
    }

    /// Sets the entry flags.
    pub fn set_flags(&mut self, flags: PageFlags) {
        self.raw = (self.raw & !0xFFF) | flags.bits();
    }

    /// Returns the flags.
    pub fn flags(&self) -> PageFlags {
        PageFlags::from_bits_truncate(self.raw & 0xFFF)
    }
}

/// Page table level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageTableLevel {
    /// Level 4 (PML4) - top level.
    Level4,
    /// Level 3 (PDP) - page directory pointer.
    Level3,
    /// Level 2 (PD) - page directory.
    Level2,
    /// Level 1 (PT) - page table.
    Level1,
}

/// Page table.
#[repr(C, align(4096))]
pub struct PageTable {
    /// The entries (512 entries per table on x86_64).
    pub entries: [PageTableEntry; 512],
}

impl PageTable {
    /// Creates a new empty page table.
    pub const fn new() -> Self {
        Self {
            entries: [PageTableEntry::new(0); 512],
        }
    }

    /// Returns the physical address of this page table.
    pub fn physical_address(&self) -> usize {
        self as *const Self as usize
    }

    /// Clears all entries.
    pub fn clear(&mut self) {
        for entry in &mut self.entries {
            entry.raw = 0;
        }
    }

    /// Returns the number of present entries.
    pub fn present_count(&self) -> usize {
        self.entries.iter().filter(|e| e.present()).count()
    }
}

/// Address space.
pub struct AddressSpace {
    /// The page table for this address space (PML4).
    pub page_table: &'static mut PageTable,
    /// The base virtual address.
    pub base: usize,
    /// The size of the address space.
    pub size: usize,
}

impl AddressSpace {
    /// Creates a new address space.
    pub fn new(page_table: &'static mut PageTable) -> Self {
        Self {
            page_table,
            base: 0,
            size: 0,
        }
    }

    /// Maps a virtual page to a physical frame.
    pub fn map(&mut self, virt: VirtPage, phys: usize, flags: PageFlags) -> Result<(), ()> {
        let virt_addr = virt.address();
        let indices = Self::page_table_indices(virt_addr);

        // Walk the page tables
        let mut current_table = self.page_table as *mut PageTable;
        for level in [PageTableLevel::Level4, PageTableLevel::Level3, PageTableLevel::Level2] {
            let entry = unsafe { &mut (*current_table).entries[indices[level as usize]] };

            if !entry.present() {
                // Allocate a new page table
                let new_table_addr = phys;
                let new_table = new_table_addr as *mut PageTable;
                unsafe {
                    (*new_table).clear();
                }
                entry.raw = (new_table_addr << 12) | PageFlags::PRESENT.bits() | PageFlags::WRITABLE.bits();
            }

            current_table = (entry.frame_address()) as *mut PageTable;
        }

        // Map the final page
        let entry = unsafe { &mut (*current_table).entries[indices[0]] };
        entry.raw = (phys << 12) | flags.bits();

        log::trace!("Mapped 0x{:x} -> 0x{:x}", virt_addr, phys);
        Ok(())
    }

    /// Unmaps a virtual page.
    pub fn unmap(&mut self, virt: VirtPage) -> Result<(), ()> {
        let virt_addr = virt.address();
        let indices = Self::page_table_indices(virt_addr);

        let mut current_table = self.page_table as *mut PageTable;
        for level in [PageTableLevel::Level4, PageTableLevel::Level3, PageTableLevel::Level2] {
            let entry = unsafe { &mut (*current_table).entries[indices[level as usize]] };
            if !entry.present() {
                return Err(());
            }
            current_table = (entry.frame_address()) as *mut PageTable;
        }

        let entry = unsafe { &mut (*current_table).entries[indices[0]] };
        if !entry.present() {
            return Err(());
        }

        let phys = entry.frame_address();
        entry.raw = 0;

        log::trace!("Unmapped 0x{:x} -> 0x{:x}", virt_addr, phys);
        Ok(())
    }

    /// Looks up a virtual address.
    pub fn lookup(&self, virt: VirtPage) -> Result<usize, ()> {
        let virt_addr = virt.address();
        let indices = Self::page_table_indices(virt_addr);

        let mut current_table = self.page_table as *const PageTable;
        for level in [PageTableLevel::Level4, PageTableLevel::Level3, PageTableLevel::Level2] {
            let entry = unsafe { &(*current_table).entries[indices[level as usize]] };
            if !entry.present() {
                return Err(());
            }
            current_table = (entry.frame_address()) as *const PageTable;
        }

        let entry = unsafe { &(*current_table).entries[indices[0]] };
        if !entry.present() {
            return Err(());
        }

        Ok(entry.frame_address())
    }

    /// Returns the page table indices for a virtual address.
    #[inline(always)]
    fn page_table_indices(virt_addr: usize) -> [usize; 4] {
        [
            (virt_addr >> 12) & 0x1FF,
            (virt_addr >> 21) & 0x1FF,
            (virt_addr >> 30) & 0x1FF,
            (virt_addr >> 39) & 0x1FF,
        ]
    }

    /// Initializes the address space.
    pub fn init(&mut self) {
        log::info!("Address space initialized");
    }
}

/// Creates a new address space.
pub fn create_address_space() -> Result<AddressSpace, ()> {
    let frame = 0usize;
    let page_table = frame as *mut PageTable;
    unsafe {
        (*page_table).clear();
    }
    Ok(AddressSpace::new(unsafe { &mut *page_table }))
}

/// Switches to the given address space.
///
/// # Safety
///
/// The address space must be valid and the page tables must be properly
/// set up in physical memory.
pub unsafe fn switch_address_space(addr_space: &AddressSpace) {
    unsafe {
        lunar_arch::write_cr3(addr_space.page_table.physical_address() as u64);
    }
}

/// Handles a page fault.
///
/// # Safety
///
/// This function is called from interrupt context.
pub unsafe fn handle_page_fault(virt_addr: usize, flags: PageFaultFlags) {
    log::error!(
        "Page fault at 0x{:x}: {:?}",
        virt_addr,
        flags
    );

    // Try to handle the page fault by allocating a page
    if flags.present {
        // Write to a read-only page
        log::error!("Segmentation fault at 0x{:x}", virt_addr);
    } else {
        // Page not present
        log::error!("Page not present at 0x{:x}", virt_addr);
    }
}

/// Page fault flags.
#[derive(Debug, Clone, Copy)]
pub struct PageFaultFlags {
    /// Whether the page was present.
    pub present: bool,
    /// Whether the access was a write.
    pub write: bool,
    /// Whether the access was in user mode.
    pub user: bool,
    /// Whether the access was an instruction fetch.
    pub instruction_fetch: bool,
}

impl PageFaultFlags {
    /// Creates page fault flags from the error code.
    pub fn from_error_code(error_code: usize) -> Self {
        Self {
            present: error_code & 1 != 0,
            write: error_code & 2 != 0,
            user: error_code & 4 != 0,
            instruction_fetch: error_code & 16 != 0,
        }
    }
}
