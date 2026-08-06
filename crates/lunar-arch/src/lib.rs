//! Architecture-specific code for LunarOS.
//!
//! This crate provides architecture-specific implementations for
//! the supported target architectures: x86_64, ARM64, and RISC-V.
//!
//! # Modules
//!
//! | Module | Description |
//! |--------|-------------|
//! | `x86_64` | x86_64-specific code |
//! | `aarch64` | ARM64-specific code |
//! | `riscv64` | RISC-V-specific code |
//!
//! # Design
//!
//! Each architecture module provides the low-level primitives
//! needed by the kernel and HAL. These include:
//! - CPU startup and initialization
//! - Context switching
//! - Interrupt entry and exit
//! - Memory management primitives
//! - Atomic operations
//! - Timer access

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

pub mod x86_64;
pub mod aarch64;
pub mod riscv64;

/// The current target architecture.
pub const TARGET_ARCH: &str = {
    if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "riscv64") {
        "riscv64"
    } else {
        "unknown"
    }
};

/// Initializes architecture-specific code.
pub fn init() {
    log::info!("Architecture module initialized for {}", TARGET_ARCH);
}

/// Reads the current timestamp counter (TSC).
///
/// This is a convenience wrapper that calls the architecture-specific
/// implementation.
pub fn read_tsc() -> u64 {
    x86_64::read_tsc()
}

/// Returns the number of CPU cores.
pub fn cpu_count() -> usize {
    x86_64::cpu_count()
}

/// Returns the current CPU core ID.
pub fn current_cpu_id() -> usize {
    x86_64::current_cpu_id()
}

/// Stops the current CPU core until the next interrupt.
pub fn halt() {
    x86_64::halt();
}

/// Flushes the TLB for the current address space.
pub fn flush_tlb() {
    x86_64::flush_tlb();
}

/// Enables interrupts.
pub fn enable_interrupts() {
    unsafe { x86_64::enable_interrupts(); }
}

/// Disables interrupts.
pub fn disable_interrupts() {
    unsafe { x86_64::disable_interrupts(); }
}

/// Reads a model-specific register (MSR).
///
/// # Safety
///
/// The caller must ensure that the MSR address is valid for the
/// current CPU and that reading it is safe.
pub unsafe fn read_msr(msr: u32) -> u64 {
    unsafe { x86_64::read_msr(msr) }
}

/// Writes a model-specific register (MSR).
///
/// # Safety
///
/// The caller must ensure that the MSR address is valid for the
/// current CPU and that writing to it is safe.
pub unsafe fn write_msr(msr: u32, value: u64) {
    unsafe { x86_64::write_msr(msr, value); }
}

/// Reads the CR0 control register.
pub fn read_cr0() -> u64 {
    x86_64::read_cr0()
}

/// Writes the CR0 control register.
///
/// # Safety
///
/// The caller must ensure that the value written is valid and does
/// not corrupt the CPU state.
pub unsafe fn write_cr0(cr0: u64) {
    unsafe { x86_64::write_cr0(cr0); }
}

/// Reads the CR2 control register (page fault linear address).
pub fn read_cr2() -> u64 {
    x86_64::read_cr2()
}

/// Reads the CR3 control register (page directory base).
pub fn read_cr3() -> u64 {
    x86_64::read_cr3()
}

/// Writes the CR3 control register (page directory base).
///
/// # Safety
///
/// The caller must ensure that the page directory base is valid
/// and that the CR3 register is being updated safely.
pub unsafe fn write_cr3(cr3: u64) {
    unsafe { x86_64::write_cr3(cr3); }
}

/// Reads the CR4 control register.
pub fn read_cr4() -> u64 {
    x86_64::read_cr4()
}

/// Writes the CR4 control register.
///
/// # Safety
///
/// The caller must ensure that the value written is valid and does
/// not corrupt the CPU state.
pub unsafe fn write_cr4(cr4: u64) {
    unsafe { x86_64::write_cr4(cr4); }
}
