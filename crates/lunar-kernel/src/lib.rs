//! Core kernel for LunarOS.
//!
//! The kernel is the heart of the operating system. It provides:
//! - Preemptive multitasking scheduler
//! - System call interface
//! - Interrupt handling
//! - Inter-process communication
//! - Memory management integration
//! - Driver framework integration
//!
//! # Architecture
//!
//! The kernel is structured around several core subsystems:
//!
//! 1. **Scheduler** (`scheduler`) - Preemptive priority-based scheduling
//! 2. **System Calls** (`syscall`) - User-kernel interface
//! 3. **Interrupts** (`interrupt`) - Hardware and software interrupt handling
//! 4. **IPC** (`ipc`) - Message passing and shared memory
//! 5. **Process Management** (`process`) - Process creation and termination
//! 6. **Thread Management** (`thread`) - Thread scheduling and TLS
//! 7. **Driver Framework** (`driver`) - Modular driver loading
//! 8. **Logging** (`log`) - Kernel logging and debugging
//!
//! # Safety
//!
//! This crate contains `unsafe` code where required for low-level kernel
//! operations. All unsafe blocks are documented with the specific safety
//! invariants they maintain.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

extern crate alloc;

use alloc::vec::Vec;

use core::fmt;
use core::ptr;

use alloc::alloc::GlobalAlloc;
use core::sync::atomic::{AtomicUsize, Ordering};

static HEAP_START: AtomicUsize = AtomicUsize::new(0x100000);
static HEAP_END: AtomicUsize = AtomicUsize::new(0x100000 + 16 * 1024 * 1024);

struct BumpAllocator;

unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        let size = layout.size().max(layout.align());
        let align = layout.align();
        let start = HEAP_START.fetch_add(size, Ordering::SeqCst);
        let aligned = (start + align - 1) & !(align - 1);
        if aligned + size > HEAP_END.load(Ordering::SeqCst) {
            return ptr::null_mut();
        }
        aligned as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: core::alloc::Layout) {}
}

#[global_allocator]
static GLOBAL: BumpAllocator = BumpAllocator;

pub mod scheduler;
pub mod syscall;
pub mod interrupt;
pub mod ipc;
pub mod process;
pub mod thread;
pub mod driver;
pub mod log;
pub mod panic;

/// The kernel version string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The kernel build timestamp.
pub const BUILD_TIMESTAMP: &str = "unknown";

/// The kernel git revision.
pub const GIT_REVISION: &str = "unknown";

/// Kernel information structure.
#[derive(Debug, Clone, Copy)]
pub struct KernelInfo {
    /// The kernel name.
    pub name: &'static str,
    /// The kernel version.
    pub version: &'static str,
    /// The build timestamp.
    pub build_timestamp: &'static str,
    /// The target architecture.
    pub arch: &'static str,
}

impl KernelInfo {
    /// Creates a new kernel info structure.
    pub const fn new(
        name: &'static str,
        version: &'static str,
        build_timestamp: &'static str,
        arch: &'static str,
    ) -> Self {
        Self {
            name,
            version,
            build_timestamp,
            arch,
        }
    }
}

/// Returns the global kernel info.
pub const fn kernel_info() -> KernelInfo {
    KernelInfo::new(
        "LunarOS",
        VERSION,
        BUILD_TIMESTAMP,
        "unknown",
    )
}

/// Initializes the kernel.
///
/// This function performs early kernel setup including:
/// 1. Initializing the memory manager
/// 2. Setting up interrupt controllers
/// 3. Initializing the scheduler
/// 4. Setting up the IPC system
/// 5. Loading the driver framework
/// 6. Starting the idle task
///
/// # Safety
///
/// This function must be called exactly once during boot, before any
/// other kernel subsystems are used. It must be called with interrupts
/// disabled.
pub unsafe fn init() {
    crate::interrupt::init();
    crate::scheduler::init();
    crate::ipc::init();
    crate::driver::init();
    crate::process::init();
    crate::thread::init();
}

/// Handles a kernel panic.
///
/// This function is called when a kernel panic occurs. It:
/// 1. Disables interrupts
/// 2. Prints the panic message to the console and serial port
/// 3. Generates a crash dump if configured
/// 4. Halts the system
///
/// # Arguments
///
/// * `info` - The panic information including message and location.
///
/// # Returns
///
/// This function never returns.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    crate::panic::handle(info);
}

/// The kernel error type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelError {
    /// Out of memory.
    OutOfMemory,
    /// Invalid address.
    InvalidAddress,
    /// Permission denied.
    PermissionDenied,
    /// Resource busy.
    ResourceBusy,
    /// Not found.
    NotFound,
    /// Invalid argument.
    InvalidArgument,
    /// I/O error.
    IoError,
    /// Timeout.
    Timeout,
    /// Already exists.
    AlreadyExists,
    /// Not implemented.
    NotImplemented,
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelError::OutOfMemory => write!(f, "Out of memory"),
            KernelError::InvalidAddress => write!(f, "Invalid address"),
            KernelError::PermissionDenied => write!(f, "Permission denied"),
            KernelError::ResourceBusy => write!(f, "Resource busy"),
            KernelError::NotFound => write!(f, "Not found"),
            KernelError::InvalidArgument => write!(f, "Invalid argument"),
            KernelError::IoError => write!(f, "I/O error"),
            KernelError::Timeout => write!(f, "Timeout"),
            KernelError::AlreadyExists => write!(f, "Already exists"),
            KernelError::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

impl core::error::Error for KernelError {}