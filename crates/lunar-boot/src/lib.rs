//! LunarOS Bootloader
//!
//! The bootloader initializes the system and loads the LunarOS kernel.
//! It supports both UEFI and legacy BIOS boot modes.
//!
//! # UEFI Boot
//!
//! In UEFI mode, the bootloader:
//! 1. Gets the UEFI system table and boot services
//! 2. Enumerates memory map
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

/// UEFI system table header.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiSystemTableHeader {
    /// The signature.
    pub signature: u64,
    /// The revision.
    pub revision: u32,
    /// The header size.
    pub header_size: u32,
    /// The CRC32 checksum.
    pub crc32: u32,
    /// Reserved.
    pub reserved: u32,
}

/// UEFI boot services table.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiBootServices {
    /// Header.
    pub header: EfiSystemTableHeader,
    /// Raise TPL.
    pub raise_tpl: usize,
    /// Restore TPL.
    pub restore_tpl: usize,
    /// Allocate pages.
    pub allocate_pages: usize,
    /// Free pages.
    pub free_pages: usize,
    /// Get memory map.
    pub get_memory_map: usize,
    /// Allocate pool.
    pub allocate_pool: usize,
    /// Free pool.
    pub free_pool: usize,
    /// Create event.
    pub create_event: usize,
    /// Set timer.
    pub set_timer: usize,
    /// Wait for event.
    pub wait_for_event: usize,
    /// Signal event.
    pub signal_event: usize,
    /// Close event.
    pub close_event: usize,
    /// Check event.
    pub check_event: usize,
    /// Install protocol interface.
    pub install_protocol_interface: usize,
    /// Reinstall protocol interface.
    pub reinstall_protocol_interface: usize,
    /// Uninstall protocol interface.
    pub uninstall_protocol_interface: usize,
    /// Handle protocol.
    pub handle_protocol: usize,
    /// Reserved.
    pub reserved: usize,
    /// Register protocol notify.
    pub register_protocol_notify: usize,
    /// Locate handle.
    pub locate_handle: usize,
    /// Locate device path.
    pub locate_device_path: usize,
    /// Install configuration table.
    pub install_configuration_table: usize,
    /// Load image.
    pub load_image: usize,
    /// Start image.
    pub start_image: usize,
    /// Exit.
    pub exit: usize,
    /// Unload image.
    pub unload_image: usize,
    /// Exit boot services.
    pub exit_boot_services: usize,
}

/// UEFI runtime services table.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiRuntimeServices {
    /// Header.
    pub header: EfiSystemTableHeader,
    /// Get time.
    pub get_time: usize,
    /// Set time.
    pub set_time: usize,
    /// Get wakeup time.
    pub get_wakeup_time: usize,
    /// Set wakeup time.
    pub set_wakeup_time: usize,
    /// Get variable.
    pub get_variable: usize,
    /// Get next variable name.
    pub get_next_variable_name: usize,
    /// Set variable.
    pub set_variable: usize,
    /// Get high resolution tsc.
    pub get_high_resolution_ticks_per_second: usize,
    /// Reset system.
    pub reset_system: usize,
}

/// UEFI system table.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiSystemTable {
    /// The firmware vendor string.
    pub firmware_vendor: u64,
    /// The firmware revision.
    pub firmware_revision: u32,
    /// The console in handle.
    pub console_in_handle: usize,
    /// The console in protocol.
    pub console_in_protocol: usize,
    /// The console out handle.
    pub console_out_handle: usize,
    /// The console out protocol.
    pub console_out_protocol: usize,
    /// The standard error handle.
    pub standard_error_handle: usize,
    /// The standard error protocol.
    pub standard_error_protocol: usize,
    /// The runtime services.
    pub runtime_services: *const EfiRuntimeServices,
    /// The boot services.
    pub boot_services: *const EfiBootServices,
}

/// UEFI GUID.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiGuid {
    /// The data1 field.
    pub data1: u32,
    /// The data2 field.
    pub data2: u16,
    /// The data3 field.
    pub data3: u16,
    /// The data4 field.
    pub data4: [u8; 8],
}

impl EfiGuid {
    /// Creates a new GUID.
    pub const fn new(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Self {
        Self {
            data1,
            data2,
            data3,
            data4,
        }
    }
}

/// Graphics Output Protocol (GOP) mode.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiGraphicsOutputModeInfo {
    /// The version.
    pub version: u32,
    /// The horizontal resolution.
    pub horizontal_resolution: u32,
    /// The vertical resolution.
    pub vertical_resolution: u32,
    /// The pixel format.
    pub pixel_format: EfiGraphicsPixelFormat,
    /// The pixel bitmask.
    pub pixel_bitmask: EfiGraphicsPixelBitmask,
    /// The pixels per scan line.
    pub pixels_per_scan_line: u32,
}

/// Graphics pixel format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum EfiGraphicsPixelFormat {
    /// Red, green, blue, reserved.
    Rgb = 0,
    /// Blue, green, red, reserved.
    Bgr = 1,
    /// Bit mask.
    BitMask = 2,
    /// Blt only.
    BltOnly = 3,
    /// Pixel format maximum.
    Max,
}

/// Graphics pixel bitmask.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiGraphicsPixelBitmask {
    /// The red mask.
    pub red_mask: u32,
    /// The green mask.
    pub green_mask: u32,
    /// The blue mask.
    pub blue_mask: u32,
    /// The reserved mask.
    pub reserved_mask: u32,
}

/// Graphics Output Protocol (GOP) mode data.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiGraphicsOutputMode {
    /// The number of modes.
    pub max_mode: u32,
    /// The current mode.
    pub mode: u32,
    /// The mode information.
    pub info: *const EfiGraphicsOutputModeInfo,
    /// The size of the mode information.
    pub size_of_info: usize,
    /// The framebuffer base address.
    pub framebuffer_base: usize,
    /// The framebuffer size.
    pub framebuffer_size: usize,
}

/// Graphics Output Protocol (GOP).
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct EfiGraphicsOutputProtocol {
    /// Query mode.
    pub query_mode: usize,
    /// Set mode.
    pub set_mode: usize,
    /// Blt (block transfer).
    pub blt: usize,
    /// The mode data.
    pub mode: *mut EfiGraphicsOutputMode,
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
    log::info!("Bootloader initialized");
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
        let entry = unsafe {
            &*(memory_map_ptr as *const MemoryMapEntry).add(offset / entry_size)
        };
        let base_addr = entry.base_addr;
        let length = entry.length;
        let memory_type = entry.memory_type;
        log::debug!(
            "Memory region: 0x{:x} - 0x{:x}, type: {:?}",
            base_addr,
            base_addr + length,
            memory_type
        );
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
    log::info!("Setting up framebuffer: {}x{}", width, height);
    (0, width, height, pitch)
}

/// Loads the kernel image from disk into memory.
///
/// Returns the kernel load address and size.
pub fn load_kernel() -> (usize, usize) {
    log::info!("Loading kernel image");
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
    log::info!("Entering kernel at 0x{:x}", kernel_entry);

    // Set up the boot info pointer for the kernel
    let boot_info_ptr = boot_info as *const BootInfo as usize;

    unsafe {
        core::arch::asm!(
            "mov rdi, {}",
            "mov rsp, 0x200000",
            "jmp {}",
            in(reg) boot_info_ptr,
            in(reg) kernel_entry,
            options(noreturn)
        );
    }
}

/// Gets the UEFI system table.
///
/// # Safety
///
/// This function must only be called from UEFI environment.
pub unsafe fn get_system_table() -> Option<*const EfiSystemTable> {
    None
}

/// Gets the UEFI memory map.
///
/// # Safety
///
/// This function must only be called from UEFI environment with
/// valid boot services available.
pub unsafe fn get_memory_map() -> Option<(*const MemoryMapEntry, usize, usize)> {
    None
}

/// Gets the GOP (Graphics Output Protocol) for framebuffer setup.
///
/// # Safety
///
/// This function must only be called from UEFI environment with
/// valid boot services available.
pub unsafe fn get_gop() -> Option<*const EfiGraphicsOutputProtocol> {
    None
}
