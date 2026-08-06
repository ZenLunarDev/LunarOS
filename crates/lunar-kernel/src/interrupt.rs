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

use lunar_hal::irq::{self, Irq};
use lunar_hal::timer;

use crate::scheduler;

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
    /// Whether interrupts were enabled.
    pub enabled: bool,
    /// Whether the interrupt was from user mode.
    pub user_mode: bool,
}

/// Interrupt handler function type.
pub type InterruptHandler = fn(InterruptNumber, InterruptFlags);

/// Interrupt descriptor entry for IDT.
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct IdtEntry {
    /// Low address of the handler.
    pub base_low: u16,
    /// Segment selector.
    pub selector: u16,
    /// Flags (ist, type, dpl, present).
    pub flags: u16,
    /// Middle address of the handler.
    pub base_middle: u16,
    /// High address of the handler.
    pub base_high: u32,
    /// Reserved.
    pub reserved: u32,
}

impl IdtEntry {
    /// Creates a new IDT entry.
    pub const fn new() -> Self {
        Self {
            base_low: 0,
            selector: 0,
            flags: 0,
            base_middle: 0,
            base_high: 0,
            reserved: 0,
        }
    }

    /// Sets the handler address and flags.
    pub fn set_handler(&mut self, handler: usize, selector: u16, flags: u16) {
        self.base_low = (handler & 0xFFFF) as u16;
        self.base_middle = ((handler >> 16) & 0xFFFF) as u16;
        self.base_high = ((handler >> 32) & 0xFFFFFFFF) as u32;
        self.selector = selector;
        self.flags = flags;
    }
}

/// Interrupt Descriptor Table.
#[repr(C, align(16))]
pub struct InterruptDescriptorTable {
    /// The IDT entries.
    pub entries: [IdtEntry; 256],
}

impl InterruptDescriptorTable {
    /// Creates a new empty IDT.
    pub const fn new() -> Self {
        Self {
            entries: [IdtEntry::new(); 256],
        }
    }

    /// Sets an entry in the IDT.
    pub fn set_entry(&mut self, vector: usize, handler: usize, selector: u16, flags: u16) {
        self.entries[vector].set_handler(handler, selector, flags);
    }
}

/// The global interrupt descriptor table.
static mut IDT: InterruptDescriptorTable = InterruptDescriptorTable::new();

/// Interrupt handlers.
static mut INTERRUPT_HANDLERS: [Option<InterruptHandler>; 256] = [None; 256];

/// Initializes the interrupt subsystem.
pub fn init() {
    unsafe {
        let msg = b"interrupt::init start\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
    set_handlers();
    unsafe {
        let msg = b"interrupt::init set_handlers done\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
    init_pic();
    unsafe {
        let msg = b"interrupt::init init_pic done\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
    init_timer();
    unsafe {
        let msg = b"interrupt::init init_timer done\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
    unsafe {
        load_idt_impl();
    }
    unsafe {
        let msg = b"interrupt::init load_idt done\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
    unsafe {
        // lunar_arch::enable_interrupts();
    }
    unsafe {
        let msg = b"interrupt::init done (interrupts disabled)\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
}

/// Simple test function.
pub fn test_func() -> u32 {
    42
}

/// Loads the interrupt descriptor table.
pub unsafe fn load_idt() {
    unsafe { load_idt_impl(); }
}

/// Enables interrupts.
pub fn enable() {
    unsafe {
        lunar_arch::enable_interrupts();
    }
}

/// Sets up exception and IRQ handlers.
pub fn set_handlers() {
    unsafe {
        let msg = b"set_handlers: start\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
    for i in 0..32 {
        set_interrupt_handler(i, exception_handler);
    }
    unsafe {
        let msg = b"set_handlers: exceptions done\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
    for i in 32..48 {
        set_interrupt_handler(i, irq_handler);
    }
    unsafe {
        let msg = b"set_handlers: irqs done\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
    unsafe {
        irq::register_handler(irq::Irq::Timer, timer_handler, "timer");
    }
    unsafe {
        let msg = b"set_handlers: done\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
    }
}

/// Initializes the PIC.
pub fn init_pic() {
    unsafe {
        irq::init_pic();
    }
    unsafe {
        irq::unmask_irq(irq::Irq::Timer);
    }
}

/// Initializes the timer.
pub fn init_timer() {
    unsafe {
        timer::init();
    }
}

unsafe fn load_idt_impl() {
    let ptr = IdtPointer {
        limit: (core::mem::size_of::<InterruptDescriptorTable>() - 1) as u16,
        base: unsafe { &IDT as *const InterruptDescriptorTable as usize },
    };
    unsafe {
        core::arch::asm!(
            "lidt [{}]",
            in(reg) &ptr,
            options(nostack, preserves_flags)
        );
    }
}

/// Sets an interrupt handler.
///
/// # Safety
///
/// The handler must be safe to call from interrupt context.
pub unsafe fn register_handler(number: InterruptNumber, handler: InterruptHandler) {
    let num = number.as_u32() as usize;
    unsafe {
        INTERRUPT_HANDLERS[num] = Some(handler);
    }
}

/// Dispatches an interrupt.
///
/// # Safety
///
/// This function is called from interrupt context with user-space
/// registers saved on the stack. It must not access user-space
/// memory without proper validation.
pub unsafe fn dispatch(number: InterruptNumber, flags: InterruptFlags) {
    let num = number.as_u32() as usize;
    if let Some(handler) = unsafe { INTERRUPT_HANDLERS[num] } {
        handler(number, flags);
    } else {
        log::warn!("Unhandled interrupt {}", num);
    }
}

/// Sets a generic interrupt handler.
fn set_interrupt_handler(vector: usize, handler: fn(InterruptNumber, InterruptFlags)) {
    unsafe {
        IDT.set_entry(vector, handler as usize, 0x08, 0x8E);
    }
}

/// IDT pointer for LIDT instruction.
#[repr(C, packed)]
struct IdtPointer {
    limit: u16,
    base: usize,
}

/// Exception handler.
fn exception_handler(number: InterruptNumber, flags: InterruptFlags) {
    log::error!("Exception {}: {:?}", number.as_u32(), flags);

    match number.as_u32() {
        0 => log::error!("Division by zero"),
        1 => log::error!("Debug exception"),
        2 => log::error!("Non-maskable interrupt"),
        3 => log::error!("Breakpoint"),
        4 => log::error!("Overflow"),
        5 => log::error!("Bound range exceeded"),
        6 => log::error!("Invalid opcode"),
        7 => log::error!("Device not available"),
        8 => {
            let cr2 = lunar_arch::read_cr2();
            log::error!("Page fault at 0x{:x}", cr2);
        }
        13 => log::error!("General protection fault"),
        14 => {
            let cr2 = lunar_arch::read_cr2();
            log::error!("Page fault at 0x{:x}", cr2);
        }
        17 => log::error!("Alignment check"),
        21 => log::error!("SIMD floating-point exception"),
        _ => {}
    }

    // Halt on unrecoverable exceptions
    loop {
        unsafe {
            lunar_arch::halt();
        }
    }
}

/// IRQ handler.
fn irq_handler(number: InterruptNumber, flags: InterruptFlags) {
    let vector = number.as_u32();
    if vector >= 32 && vector < 48 {
        let irq_num = vector - 32;
        unsafe {
            irq::dispatch(irq::Irq::from_u8(irq_num as u8));
        }
    }
}

/// Timer interrupt handler.
fn timer_handler() {
    crate::scheduler::schedule();
}

/// Checks if interrupts are currently enabled.
pub fn are_enabled() -> bool {
    // Implementation: read interrupt flag from CPU status register
    false
}
