//! x86_64 architecture-specific code.
//!
//! This module provides low-level primitives for the x86_64
//! architecture, including CPU control, memory management,
//! interrupt handling, and context switching.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use core::arch::asm;

/// Reads the current timestamp counter (TSC).
///
/// Uses the RDTSC instruction which is available on all x86_64 CPUs.
#[inline(always)]
pub fn read_tsc() -> u64 {
    let mut low: u32;
    let mut high: u32;
    unsafe {
        asm!(
            "rdtsc",
            out("eax") low,
            out("edx") high,
            options(nostack, preserves_flags)
        );
    }
    ((high as u64) << 32) | (low as u64)
}

/// Returns the number of CPU cores detected during boot.
///
/// This value is set by the bootloader or early kernel initialization.
static mut CPU_COUNT: usize = 1;

/// Returns the number of CPU cores.
#[inline(always)]
pub fn cpu_count() -> usize {
    unsafe { CPU_COUNT }
}

/// Sets the number of CPU cores.
///
/// # Safety
///
/// This function must only be called during early boot before any
/// other CPU core is started.
#[inline(always)]
pub unsafe fn set_cpu_count(count: usize) {
    unsafe {
        CPU_COUNT = count;
    }
}

/// Returns the current CPU core ID.
///
/// Reads the Local APIC ID to determine which CPU core is executing.
#[inline(always)]
pub fn current_cpu_id() -> usize {
    let apic_id: u32;
    unsafe {
        asm!(
            "mov eax, 1",
            "cpuid",
            "mov {0:e}, ebx",
            "shr {0:e}, 24",
            out(reg) apic_id,
            out("eax") _,
            out("ecx") _,
            out("edx") _,
            options(nostack, preserves_flags)
        );
    }
    apic_id as usize
}

/// Stops the current CPU core until the next interrupt.
///
/// Uses the HLT instruction which puts the CPU in a low-power state
/// until an interrupt occurs.
#[inline(always)]
pub fn halt() {
    unsafe {
        asm!("hlt", options(nostack, preserves_flags));
    }
}

/// Flushes the TLB for the current address space.
///
/// Uses the INVLPG instruction to invalidate a single page translation.
/// For a full TLB flush, use `flush_tlb_global()`.
#[inline(always)]
pub fn flush_tlb() {
    unsafe {
        asm!("invlpg [0]", options(nostack, preserves_flags));
    }
}

/// Flushes the entire TLB.
#[inline(always)]
pub fn flush_tlb_global() {
    unsafe {
        let cr3: u64;
        asm!("mov {}, cr3", out(reg) cr3, options(nostack, preserves_flags));
        asm!("mov cr3, {}", in(reg) cr3, options(nostack, preserves_flags));
    }
}

/// Enables interrupts.
#[inline(always)]
pub fn enable_interrupts() {
    unsafe {
        asm!("sti", options(nostack, preserves_flags));
    }
}

/// Disables interrupts.
#[inline(always)]
pub fn disable_interrupts() {
    unsafe {
        asm!("cli", options(nostack, preserves_flags));
    }
}

/// Reads a model-specific register (MSR).
///
/// # Safety
///
/// The caller must ensure that the MSR address is valid for the
/// current CPU and that reading it is safe.
#[inline(always)]
pub unsafe fn read_msr(msr: u32) -> u64 {
    let low: u32;
    let high: u32;
    unsafe {
        asm!(
            "rdmsr",
            in("ecx") msr,
            out("eax") low,
            out("edx") high,
            options(nostack, preserves_flags)
        );
    }
    ((high as u64) << 32) | (low as u64)
}

/// Writes a model-specific register (MSR).
///
/// # Safety
///
/// The caller must ensure that the MSR address is valid for the
/// current CPU and that writing to it is safe.
#[inline(always)]
pub unsafe fn write_msr(msr: u32, value: u64) {
    let low = value as u32;
    let high = (value >> 32) as u32;
    unsafe {
        asm!(
            "wrmsr",
            in("ecx") msr,
            in("eax") low,
            in("edx") high,
            options(nostack, preserves_flags)
        );
    }
}

/// Reads the CR0 control register.
#[inline(always)]
pub fn read_cr0() -> u64 {
    let cr0: u64;
    unsafe {
        asm!("mov {}, cr0", out(reg) cr0, options(nostack, preserves_flags));
    }
    cr0
}

/// Writes the CR0 control register.
///
/// # Safety
///
/// The caller must ensure that the value written is valid and does
/// not corrupt the CPU state.
#[inline(always)]
pub unsafe fn write_cr0(cr0: u64) {
    unsafe {
        asm!("mov cr0, {}", in(reg) cr0, options(nostack, preserves_flags));
    }
}

/// Reads the CR2 control register (page fault linear address).
#[inline(always)]
pub fn read_cr2() -> u64 {
    let cr2: u64;
    unsafe {
        asm!("mov {}, cr2", out(reg) cr2, options(nostack, preserves_flags));
    }
    cr2
}

/// Reads the CR3 control register (page directory base).
#[inline(always)]
pub fn read_cr3() -> u64 {
    let cr3: u64;
    unsafe {
        asm!("mov {}, cr3", out(reg) cr3, options(nostack, preserves_flags));
    }
    cr3
}

/// Writes the CR3 control register (page directory base).
///
/// # Safety
///
/// The caller must ensure that the page directory base is valid
/// and that the CR3 register is being updated safely.
#[inline(always)]
pub unsafe fn write_cr3(cr3: u64) {
    unsafe {
        asm!("mov cr3, {}", in(reg) cr3, options(nostack, preserves_flags));
    }
}

/// Reads the CR4 control register.
#[inline(always)]
pub fn read_cr4() -> u64 {
    let cr4: u64;
    unsafe {
        asm!("mov {}, cr4", out(reg) cr4, options(nostack, preserves_flags));
    }
    cr4
}

/// Writes the CR4 control register.
///
/// # Safety
///
/// The caller must ensure that the value written is valid and does
/// not corrupt the CPU state.
#[inline(always)]
pub unsafe fn write_cr4(cr4: u64) {
    unsafe {
        asm!("mov cr4, {}", in(reg) cr4, options(nostack, preserves_flags));
    }
}

/// CPUID leaf information.
#[derive(Debug, Clone, Copy)]
pub struct CpuidInfo {
    /// EAX register value.
    pub eax: u32,
    /// EBX register value.
    pub ebx: u32,
    /// ECX register value.
    pub ecx: u32,
    /// EDX register value.
    pub edx: u32,
}

impl CpuidInfo {
    /// Executes the CPUID instruction with the given leaf.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the leaf value is valid.
    pub unsafe fn from_leaf(leaf: u32) -> Self {
        let eax: u32;
        let ecx: u32;
        let edx: u32;
        unsafe {
            asm!(
                "cpuid",
                inlateout("eax") leaf => eax,
                lateout("ecx") ecx,
                lateout("edx") edx,
                options(nostack, preserves_flags)
            );
        }
        Self { eax, ebx: 0, ecx, edx }
    }

    /// Returns the highest supported CPUID leaf.
    pub fn max_leaf() -> u32 {
        let info = unsafe { Self::from_leaf(0) };
        info.eax
    }

    /// Checks if the CPU supports SSE3.
    pub fn has_sse3() -> bool {
        let info = unsafe { Self::from_leaf(1) };
        info.ecx & (1 << 0) != 0
    }

    /// Checks if the CPU supports SSE4.1.
    pub fn has_sse41() -> bool {
        let info = unsafe { Self::from_leaf(1) };
        info.ecx & (1 << 19) != 0
    }

    /// Checks if the CPU supports SSE4.2.
    pub fn has_sse42() -> bool {
        let info = unsafe { Self::from_leaf(1) };
        info.ecx & (1 << 20) != 0
    }

    /// Checks if the CPU supports AVX.
    pub fn has_avx() -> bool {
        let info = unsafe { Self::from_leaf(1) };
        info.ecx & (1 << 28) != 0
    }

    /// Checks if the CPU supports AVX2.
    pub fn has_avx2() -> bool {
        let info = unsafe { Self::from_leaf(7) };
        let ebx = info.ebx;
        ebx & (1 << 5) != 0
    }

    /// Checks if the CPU supports long mode (64-bit).
    pub fn has_long_mode() -> bool {
        let info = unsafe { Self::from_leaf(0x80000001) };
        info.edx & (1 << 29) != 0
    }

    /// Checks if the CPU supports NX (no-execute) bit.
    pub fn has_nx() -> bool {
        let info = unsafe { Self::from_leaf(0x80000001) };
        info.edx & (1 << 20) != 0
    }

    /// Checks if the CPU supports the FXSAVE/FXRSTOR instructions.
    pub fn has_fxsave() -> bool {
        let info = unsafe { Self::from_leaf(1) };
        info.edx & (1 << 24) != 0
    }

    /// Returns the processor brand string.
    pub fn brand_string() -> [u32; 12] {
        let mut brand = [0u32; 12];
        unsafe {
            asm!(
                "mov eax, 0x80000002",
                "cpuid",
                "mov [rdi], eax",
                "mov [rdi + 4], ecx",
                "mov [rdi + 8], edx",
                "mov r10d, ebx",
                "mov [rdi + 12], r10d",
                "mov eax, 0x80000003",
                "cpuid",
                "mov [rdi + 16], eax",
                "mov [rdi + 20], ecx",
                "mov [rdi + 24], edx",
                "mov r10d, ebx",
                "mov [rdi + 28], r10d",
                "mov eax, 0x80000004",
                "cpuid",
                "mov [rdi + 32], eax",
                "mov [rdi + 36], ecx",
                "mov [rdi + 40], edx",
                "mov r10d, ebx",
                "mov [rdi + 44], r10d",
                in("rdi") brand.as_mut_ptr(),
                out("eax") _,
                out("ecx") _,
                out("edx") _,
                out("r10") _,
                options(nostack)
            );
        }
        brand
    }
}

/// Serializes the instruction stream.
///
/// Ensures that all previous instructions have been completed before
/// proceeding. This is useful for memory ordering and synchronization.
#[inline(always)]
pub fn serialize() {
    unsafe {
        asm!("cpuid", out("eax") _, out("ecx") _, out("edx") _, out("r10") _, options(nostack, preserves_flags));
    }
}

/// Reads the stack pointer.
#[inline(always)]
pub fn read_rsp() -> usize {
    let rsp: usize;
    unsafe {
        asm!("mov {}, rsp", out(reg) rsp, options(nostack));
    }
    rsp
}

/// Reads the frame pointer.
#[inline(always)]
pub fn read_rbp() -> usize {
    let rbp: usize;
    unsafe {
        asm!("mov {}, rbp", out(reg) rbp, options(nostack));
    }
    rbp
}
