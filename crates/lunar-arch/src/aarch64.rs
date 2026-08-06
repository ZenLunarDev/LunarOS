//! ARM64 (AArch64) architecture-specific code.
//!
//! This module provides low-level primitives for the ARM64
//! architecture, including CPU control, memory management,
//! interrupt handling, and context switching.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use core::arch::asm;

/// Reads the current timestamp counter (TSC).
#[inline(always)]
pub fn read_tsc() -> u64 {
    let mut val: u64;
    unsafe {
        asm!("mrs {}, cntvct_el0", out(reg) val, options(nostack, preserves_flags));
    }
    val
}

/// Returns the number of CPU cores.
#[inline(always)]
pub fn cpu_count() -> usize {
    1
}

/// Returns the current CPU core ID.
#[inline(always)]
pub fn current_cpu_id() -> usize {
    let mpidr: u64;
    unsafe {
        asm!("mrs {}, mpidr_el1", out(reg) mpidr, options(nostack, preserves_flags));
    }
    (mpidr & 0xFF) as usize
}

/// Stops the current CPU core until the next interrupt.
#[inline(always)]
pub fn halt() {
    unsafe {
        asm!("wfi", options(nostack, preserves_flags));
    }
}

/// Flushes the TLB for the current address space.
#[inline(always)]
pub fn flush_tlb() {
    unsafe {
        asm!("tlbi vmalle1is", options(nostack, preserves_flags));
    }
}

/// Enables interrupts.
#[inline(always)]
pub fn enable_interrupts() {
    unsafe {
        asm!("msr daifclr, #2", options(nostack, preserves_flags));
    }
}

/// Disables interrupts.
#[inline(always)]
pub fn disable_interrupts() {
    unsafe {
        asm!("msr daifset, #2", options(nostack, preserves_flags));
    }
}
