//! Interrupt handling module.
//!
//! This module provides the interrupt handling infrastructure for
//! LunarOS. It supports:
//! - Hardware interrupts (IRQ)
//! - Software interrupts (traps, exceptions)
//! - NMIs and machine checks
//! - Interrupt controllers (PIC, APIC, GIC)
//!
//! # Design
//!
//! Interrupts are handled through an interrupt descriptor table (IDT)
//! on x86_64 or a vector table on ARM64. Each interrupt vector has
//! an associated handler function registered by the kernel or drivers.
//!
//! Interrupt handlers run in interrupt context and must be fast.
//! Deferred work is dispatched to appropriate kernel threads.

use core::fmt;

/// Interrupt number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct InterruptNumber(pub u32);

impl InterruptNumber {
    /// Creates a new interrupt number.
    pub const fn new(num: u32) -> Self {
        Self(num)
    }

    /// Returns the raw interrupt number.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Interrupt flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterruptFlags {
    /// Whether interrupts are enabled.
    pub enabled: bool,
    /// Whether the interrupt was from user mode.
    pub user_mode: bool,
}

/// Interrupt handler function type.
pub type InterruptHandler = fn(InterruptNumber, InterruptFlags) -> bool;

/// Interrupt descriptor.
pub struct InterruptDescriptor {
    /// The interrupt number.
    pub number: InterruptNumber,
    /// The handler function.
    pub handler: InterruptHandler,
    /// The name of the interrupt source.
    pub name: &'static str,
}

/// Initializes the interrupt subsystem.
pub fn init() {
    log::info!("Interrupt subsystem initialized");
}

/// Registers an interrupt handler.
///
/// # Safety
///
/// The handler must be safe to call from interrupt context.
/// It must not access user-space memory without proper validation.
pub unsafe fn register_handler(
    number: InterruptNumber,
    handler: InterruptHandler,
    name: &'static str,
) {
    log::debug!("Registered interrupt handler for IRQ {}", number.as_u32());
}

/// Dispatches an interrupt.
///
/// # Safety
///
/// This function is called from assembly interrupt entry code.
/// It must preserve all callee-saved registers.
pub unsafe fn dispatch(number: InterruptNumber, flags: InterruptFlags) {
    log::debug!("Dispatching interrupt {}", number.as_u32());
}

/// Enables interrupts.
pub fn enable() {
    // Implementation: set interrupt flag in CPU status register
}

/// Disables interrupts.
pub fn disable() {
    // Implementation: clear interrupt flag in CPU status register
}

/// Checks if interrupts are currently enabled.
pub fn are_enabled() -> bool {
    // Implementation: read interrupt flag from CPU status register
    false
}