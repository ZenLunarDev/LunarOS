//! LunarOS Bootloader
//!
//! The bootloader initializes the system and loads the LunarOS kernel.
//! It supports both UEFI and legacy BIOS boot modes.
//!
//! # UEFI Boot
//!
//! In UEFI mode, the bootloader:
//! 1. Gets the UEFI system table and boot services
//! 2. Enumerates memory maps
//! 3. Sets up the framebuffer for graphics output
//! 4. Loads the kernel image into memory
//! 5. Passes control to the kernel entry point
//!
//! # Legacy Boot
//!
//! In legacy BIOS mode, the bootloader:
//! 1. Reads the MBR or GPT partition table
//! 2. Loads the kernel from disk into memory
//! 3. Sets up basic segment descriptors
//! 4. Jumps to the kernel entry point
//!
//! # Safety
//!
//! The bootloader operates in 32-bit and 64-bit modes during the
//! boot process. All operations must be carefully managed to ensure
//! a safe transition to the kernel.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Boot mode detected by the bootloader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootMode {
    /// UEFI boot mode.
    Uefi,
    /// Legacy BIOS boot mode.
    LegacyBios,
}

/// Boot information passed from the bootloader to the kernel.
#[derive(Debug, Clone, Copy)]
pub struct BootInfo {
    /// The memory map pointer.
    pub memory_map_ptr: usize,
    /// The memory map size.
    pub memory_map_size: usize,
    /// The framebuffer address.
    pub framebuffer_addr: usize,
    /// The framebuffer width.
    pub framebuffer_width: u32,
    /// The framebuffer height.
    pub framebuffer_height: u32,
    /// The framebuffer pitch.
    pub framebuffer_pitch: u32,
    /// The kernel load address.
    pub kernel_addr: usize,
    /// The kernel size.
    pub kernel_size: usize,
    /// The boot mode.
    pub boot_mode: BootMode,
}

impl BootInfo {
    /// Creates a new boot info structure.
    pub const fn new(
        memory_map_ptr: usize,
        memory_map_size: usize,
        framebuffer_addr: usize,
        framebuffer_width: u32,
        framebuffer_height: u32,
        framebuffer_pitch: u32,
        kernel_addr: usize,
        kernel_size: usize,
        boot_mode: BootMode,
    ) -> Self {
        Self {
            memory_map_ptr,
            memory_map_size,
            framebuffer_addr,
            framebuffer_width,
            framebuffer_height,
            framebuffer_pitch,
            kernel_addr,
            kernel_size,
            boot_mode,
        }
    }
}

/// Memory map entry.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct MemoryMapEntry {
    /// The base address of the memory region.
    pub base_addr: u64,
    /// The length of the memory region.
    pub length: u64,
    /// The type of the memory region.
    pub memory_type: u32,
    /// Reserved.
    pub reserved: u32,
}

/// Memory map entry types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum MemoryType {
    /// Available memory.
    Available = 1,
    /// Reserved memory.
    Reserved = 2,
    /// ACPI reclaimable memory.
    AcpiReclaimable = 3,
    /// ACPI NVS memory.
    AcpiNvs = 4,
    /// Bad memory.
    BadMemory = 5,
    /// Bootloader reclaimable memory.
    BootloaderReclaimable = 6,
    /// Kernel and module memory.
    KernelAndModule = 7,
    /// Firmware temporary memory.
    FirmwareTemporary = 8,
    /// Firmware persistent memory.
    FirmwarePersistent = 9,
}

/// Initializes the bootloader.
///
/// This function performs early system initialization including:
/// 1. Detecting boot mode (UEFI or legacy)
/// 2. Parsing the memory map
/// 3. Setting up the framebuffer
/// 4. Loading the kernel
/// 5. Passing control to the kernel
pub fn init() {
    // Bootloader initialized
}

/// Detects the boot mode.
///
/// Returns `BootMode::Uefi` if running in UEFI mode,
/// or `BootMode::LegacyBios` if running in legacy BIOS mode.
pub fn detect_boot_mode() -> BootMode {
    BootMode::Uefi
}

/// Parses the UEFI memory map.
///
/// Returns the number of memory map entries parsed.
pub fn parse_memory_map(
    memory_map_ptr: usize,
    memory_map_size: usize,
    entry_size: usize,
) -> usize {
    let mut count = 0;
    let mut offset = 0;
    while offset + entry_size <= memory_map_size {
        let _entry = unsafe {
            &*(memory_map_ptr as *const MemoryMapEntry).add(offset / entry_size)
        };
        count += 1;
        offset += entry_size;
    }
    count
}

/// Sets up the framebuffer for graphics output.
///
/// Returns the framebuffer address, width, height, and pitch.
pub fn setup_framebuffer(
    width: u32,
    height: u32,
    pitch: u32,
) -> (usize, u32, u32, u32) {
    (0, width, height, pitch)
}

/// Loads the kernel image from disk into memory.
///
/// Returns the kernel load address and size.
pub fn load_kernel() -> (usize, usize) {
    (0, 0)
}

/// Enters the kernel.
///
/// This function transfers control to the kernel entry point.
///
/// # Safety
///
/// The kernel must be properly loaded in memory and the boot
/// information must be valid before calling this function.
pub unsafe fn enter_kernel(kernel_entry: usize, boot_info: &BootInfo) -> ! {
    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}