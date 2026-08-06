//! RISC-V 64-bit architecture-specific code.
//!
//! This module provides low-level primitives for the RISC-V 64-bit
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
        asm!("csrr {}, time", out(reg) val, options(nostack, preserves_flags));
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
    let mhartid: usize;
    unsafe {
        asm!("csrr {}, mhartid", out(reg) mhartid, options(nostack, preserves_flags));
    }
    mhartid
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
        asm!("sfence.vma x0, x0", options(nostack, preserves_flags));
    }
}

/// Enables interrupts.
#[inline(always)]
pub fn enable_interrupts() {
    unsafe {
        asm!("csrrs zero, sstatus, {}", in(reg) (1u64 << 5), options(nostack, preserves_flags));
    }
}

/// Disables interrupts.
#[inline(always)]
pub fn disable_interrupts() {
    unsafe {
        asm!("csrrc zero, sstatus, {}", in(reg) (1u64 << 5), options(nostack, preserves_flags));
    }
}
