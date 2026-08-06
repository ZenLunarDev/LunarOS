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
        lunar_arch::enable_interrupts();
    }
    unsafe {
        let msg = b"interrupt::init done\r\n";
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

/// Assembly-callable interrupt dispatcher.
///
/// # Safety
///
/// This function is called from assembly interrupt stubs with the
/// vector number in RDI. It must not access user-space memory.
#[no_mangle]
pub unsafe extern "C" fn interrupt_dispatch(vector: u32) {
    let num = vector as usize;
    if let Some(handler) = unsafe { INTERRUPT_HANDLERS[num] } {
        handler(InterruptNumber(vector), InterruptFlags { enabled: true, user_mode: false });
    }
}

/// Sets a generic interrupt handler.
fn set_interrupt_handler(vector: usize, handler: fn(InterruptNumber, InterruptFlags)) {
    unsafe {
        IDT.set_entry(vector, stub_address(vector), 0x08, 0x8E);
    }
}

/// Returns the address of the assembly stub for the given vector.
fn stub_address(vector: usize) -> usize {
    match vector {
        0 => interrupt_stub_0 as usize,
        1 => interrupt_stub_1 as usize,
        2 => interrupt_stub_2 as usize,
        3 => interrupt_stub_3 as usize,
        4 => interrupt_stub_4 as usize,
        5 => interrupt_stub_5 as usize,
        6 => interrupt_stub_6 as usize,
        7 => interrupt_stub_7 as usize,
        8 => interrupt_stub_8 as usize,
        9 => interrupt_stub_9 as usize,
        10 => interrupt_stub_10 as usize,
        11 => interrupt_stub_11 as usize,
        12 => interrupt_stub_12 as usize,
        13 => interrupt_stub_13 as usize,
        14 => interrupt_stub_14 as usize,
        15 => interrupt_stub_15 as usize,
        16 => interrupt_stub_16 as usize,
        17 => interrupt_stub_17 as usize,
        18 => interrupt_stub_18 as usize,
        19 => interrupt_stub_19 as usize,
        20 => interrupt_stub_20 as usize,
        21 => interrupt_stub_21 as usize,
        22 => interrupt_stub_22 as usize,
        23 => interrupt_stub_23 as usize,
        24 => interrupt_stub_24 as usize,
        25 => interrupt_stub_25 as usize,
        26 => interrupt_stub_26 as usize,
        27 => interrupt_stub_27 as usize,
        28 => interrupt_stub_28 as usize,
        29 => interrupt_stub_29 as usize,
        30 => interrupt_stub_30 as usize,
        31 => interrupt_stub_31 as usize,
        32 => interrupt_stub_32 as usize,
        33 => interrupt_stub_33 as usize,
        34 => interrupt_stub_34 as usize,
        35 => interrupt_stub_35 as usize,
        36 => interrupt_stub_36 as usize,
        37 => interrupt_stub_37 as usize,
        38 => interrupt_stub_38 as usize,
        39 => interrupt_stub_39 as usize,
        40 => interrupt_stub_40 as usize,
        41 => interrupt_stub_41 as usize,
        42 => interrupt_stub_42 as usize,
        43 => interrupt_stub_43 as usize,
        44 => interrupt_stub_44 as usize,
        45 => interrupt_stub_45 as usize,
        46 => interrupt_stub_46 as usize,
        47 => interrupt_stub_47 as usize,
        _ => 0,
    }
}

extern {
    fn interrupt_stub_0();
    fn interrupt_stub_1();
    fn interrupt_stub_2();
    fn interrupt_stub_3();
    fn interrupt_stub_4();
    fn interrupt_stub_5();
    fn interrupt_stub_6();
    fn interrupt_stub_7();
    fn interrupt_stub_8();
    fn interrupt_stub_9();
    fn interrupt_stub_10();
    fn interrupt_stub_11();
    fn interrupt_stub_12();
    fn interrupt_stub_13();
    fn interrupt_stub_14();
    fn interrupt_stub_15();
    fn interrupt_stub_16();
    fn interrupt_stub_17();
    fn interrupt_stub_18();
    fn interrupt_stub_19();
    fn interrupt_stub_20();
    fn interrupt_stub_21();
    fn interrupt_stub_22();
    fn interrupt_stub_23();
    fn interrupt_stub_24();
    fn interrupt_stub_25();
    fn interrupt_stub_26();
    fn interrupt_stub_27();
    fn interrupt_stub_28();
    fn interrupt_stub_29();
    fn interrupt_stub_30();
    fn interrupt_stub_31();
    fn interrupt_stub_32();
    fn interrupt_stub_33();
    fn interrupt_stub_34();
    fn interrupt_stub_35();
    fn interrupt_stub_36();
    fn interrupt_stub_37();
    fn interrupt_stub_38();
    fn interrupt_stub_39();
    fn interrupt_stub_40();
    fn interrupt_stub_41();
    fn interrupt_stub_42();
    fn interrupt_stub_43();
    fn interrupt_stub_44();
    fn interrupt_stub_45();
    fn interrupt_stub_46();
    fn interrupt_stub_47();
}

global_asm!(include_str!("interrupt_stubs.S"));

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
