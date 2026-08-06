//! Interrupt Request (IRQ) handling for x86_64.
//!
//! This module provides IRQ management for the x86_64 architecture.
//! It supports both the legacy PIC (8259) and the modern APIC.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use crate::{PortAddress, read_port_u8, write_port_u8};

/// Legacy PIC (Programmable Interrupt Controller) ports.
pub const PIC1_CMD: u16 = 0x20;
/// PIC1 data port.
pub const PIC1_DATA: u16 = 0x21;
/// PIC2 command port.
pub const PIC2_CMD: u16 = 0xA0;
/// PIC2 data port.
pub const PIC2_DATA: u16 = 0xA1;

/// IRQ numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Irq {
    /// System timer (IRQ 0).
    Timer = 0,
    /// Keyboard controller (IRQ 1).
    Keyboard = 1,
    /// Cascade (IRQ 2).
    Cascade = 2,
    /// Serial port 2 and 4 (IRQ 3).
    Serial2 = 3,
    /// Serial port 1 and 3 (IRQ 4).
    Serial1 = 4,
    /// Reserved (IRQ 5).
    Reserved5 = 5,
    /// Floppy disk controller (IRQ 6).
    Floppy = 6,
    /// Parallel port (IRQ 7).
    ParallelPort = 7,
    /// Real-time clock (IRQ 8).
    Rtc = 8,
    /// Available (IRQ 9).
    Available9 = 9,
    /// Available (IRQ 10).
    Available10 = 10,
    /// Available (IRQ 11).
    Available11 = 11,
    /// Mouse controller (IRQ 12).
    Mouse = 12,
    /// Coprocessor (IRQ 13).
    Coprocessor = 13,
    /// Primary ATA hard disk (IRQ 14).
    AtaPrimary = 14,
    /// Secondary ATA hard disk (IRQ 15).
    AtaSecondary = 15,
}

impl Irq {
    /// Converts an IRQ number to an interrupt vector.
    pub fn to_vector(self) -> u8 {
        (self as u8) + 32
    }

    /// Converts an interrupt vector to an IRQ number.
    pub fn from_vector(vector: u8) -> Option<Self> {
        if vector >= 32 && vector < 48 {
            Some(unsafe { core::mem::transmute(vector - 32) })
        } else {
            None
        }
    }

    /// Creates an IRQ from a u8 value.
    pub fn from_u8(value: u8) -> Self {
        unsafe { core::mem::transmute(value) }
    }
}

/// IRQ handler function type.
pub type IrqHandler = fn();

/// IRQ handler entry.
#[derive(Debug, Clone, Copy)]
pub struct IrqHandlerEntry {
    /// The handler function.
    pub handler: IrqHandler,
    /// The handler name.
    pub name: &'static str,
}

static mut IRQ_HANDLERS: [Option<IrqHandlerEntry>; 16] = [None; 16];

/// Initializes the PIC (Programmable Interrupt Controller).
pub unsafe fn init_pic() {
    // log::info!("Initializing PIC");

    // Save the current masks
    let mask1 = unsafe { read_port_u8(PortAddress::new(PIC1_DATA)) };
    let mask2 = unsafe { read_port_u8(PortAddress::new(PIC2_DATA)) };

    // Initialize PIC1 (master)
    unsafe {
        write_port_u8(PortAddress::new(PIC1_CMD), 0x11);
        write_port_u8(PortAddress::new(PIC1_DATA), 0x20); // Vector offset 32
        write_port_u8(PortAddress::new(PIC1_DATA), 0x04); // Cascade on IRQ2
        write_port_u8(PortAddress::new(PIC1_DATA), 0x01); // ICW4: 8086 mode
        write_port_u8(PortAddress::new(PIC1_DATA), mask1);
    }

    // Initialize PIC2 (slave)
    unsafe {
        write_port_u8(PortAddress::new(PIC2_CMD), 0x11);
        write_port_u8(PortAddress::new(PIC2_DATA), 0x28); // Vector offset 40
        write_port_u8(PortAddress::new(PIC2_DATA), 0x02); // Cascade on IRQ2
        write_port_u8(PortAddress::new(PIC2_CMD), 0x01); // ICW4: 8086 mode
        write_port_u8(PortAddress::new(PIC2_DATA), mask2);
    }

    // log::info!("PIC initialized");
}

/// Registers an IRQ handler.
///
/// # Safety
///
/// The handler must be safe to call from interrupt context.
pub unsafe fn register_handler(irq: Irq, handler: IrqHandler, name: &'static str) {
    let idx = irq as usize;
    unsafe {
        IRQ_HANDLERS[idx] = Some(IrqHandlerEntry { handler, name });
    }
    // log::debug!("Registered IRQ handler for IRQ {}: {}", idx, name);
}

/// Unregisters an IRQ handler.
pub unsafe fn unregister_handler(irq: Irq) {
    let idx = irq as usize;
    unsafe {
        IRQ_HANDLERS[idx] = None;
    }
    // log::debug!("Unregistered IRQ handler for IRQ {}", idx);
}

/// Dispatches an IRQ.
///
/// # Safety
///
/// This function is called from interrupt context.
pub unsafe fn dispatch(irq: Irq) {
    let idx = irq as usize;
    let handler = unsafe { IRQ_HANDLERS[idx] };
    if let Some(entry) = &handler {
        (entry.handler)();
    } else {
        // log::warn!("Unhandled IRQ {}", idx);
    }

    // Send EOI to PIC
    unsafe {
        if idx >= 8 {
            write_port_u8(PortAddress::new(PIC2_CMD), 0x20);
        }
        write_port_u8(PortAddress::new(PIC1_CMD), 0x20);
    }
}

/// Masks an IRQ.
pub unsafe fn mask_irq(irq: Irq) {
    let idx = irq as usize;
    if idx < 8 {
        let mask = unsafe { read_port_u8(PortAddress::new(PIC1_DATA)) } | (1 << idx);
        unsafe { write_port_u8(PortAddress::new(PIC1_DATA), mask); }
    } else {
        let mask = unsafe { read_port_u8(PortAddress::new(PIC2_DATA)) } | (1 << (idx - 8));
        unsafe { write_port_u8(PortAddress::new(PIC2_DATA), mask); }
    }
}

/// Unmasks an IRQ.
pub unsafe fn unmask_irq(irq: Irq) {
    let idx = irq as usize;
    if idx < 8 {
        let mask = unsafe { read_port_u8(PortAddress::new(PIC1_DATA)) } & !(1 << idx);
        unsafe { write_port_u8(PortAddress::new(PIC1_DATA), mask); }
    } else {
        let mask = unsafe { read_port_u8(PortAddress::new(PIC2_DATA)) } & !(1 << (idx - 8));
        unsafe { write_port_u8(PortAddress::new(PIC2_DATA), mask); }
    }
}
