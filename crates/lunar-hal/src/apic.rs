//! Advanced Programmable Interrupt Controller (APIC) for x86_64.
//!
//! The APIC is used for interrupt delivery in multiprocessor systems.
//! It provides:
//! - Local APIC for each CPU core
//! - I/O APIC for routing external interrupts
//! - Interrupt remapping

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use crate::{PortAddress, read_port_u32, write_port_u32};

/// Local APIC registers.
#[derive(Debug, Clone, Copy)]
pub enum LocalApicRegister {
    /// Local APIC ID register.
    Id = 0x020,
    /// Local APIC version register.
    Version = 0x030,
    /// Task Priority Register.
    Tpr = 0x080,
    /// Arbitration Priority Register.
    Apr = 0x090,
    /// Processor Priority Register.
    Ppr = 0x0A0,
    /// End Of Interrupt register.
    Eoi = 0x0B0,
    /// Remote Read Register.
    Rrd = 0x0C0,
    /// Logical Destination Register.
    Ldr = 0x0D0,
    /// Destination Format Register.
    Dfr = 0x0E0,
    /// Spurious Interrupt Vector Register.
    Sivr = 0x0F0,
    /// In-Service Register (ISR).
    Isr = 0x100,
    /// Trigger Mode Register (TMR).
    Tmr = 0x180,
    /// Interrupt Request Register (IRR).
    Irr = 0x200,
    /// Error Status Register.
    Esr = 0x280,
    /// Interrupt Command Register (ICR) low.
    IcrLow = 0x300,
    /// Interrupt Command Register (ICR) high.
    IcrHigh = 0x310,
    /// LVT Timer Register.
    LvtTimer = 0x320,
    /// LVT Thermal Sensor Register.
    LvtThermal = 0x330,
    /// LVT Performance Counter Register.
    LvtPmi = 0x340,
    /// LVT LINT0 Register.
    LvtLint0 = 0x350,
    /// LVT LINT1 Register.
    LvtLint1 = 0x360,
    /// LVT Error Register.
    LvtError = 0x370,
    /// Initial Count Register (for timer).
    TimerInitialCount = 0x380,
    /// Current Count Register (for timer).
    TimerCurrentCount = 0x390,
    /// Divide Configuration Register (for timer).
    TimerDivide = 0x3E0,
}

/// Local APIC base address.
pub const LOCAL_APIC_BASE: usize = 0xFEE00000;

/// Reads a local APIC register.
///
/// # Safety
///
/// The caller must ensure that the local APIC is mapped and initialized.
pub unsafe fn read_register(reg: LocalApicRegister) -> u32 {
    let addr = (LOCAL_APIC_BASE + reg as usize) as *const u32;
    unsafe { read_port_u32(PortAddress::new(addr as u16)) }
}

/// Writes a local APIC register.
///
/// # Safety
///
/// The caller must ensure that the local APIC is mapped and initialized.
pub unsafe fn write_register(reg: LocalApicRegister, value: u32) {
    let addr = (LOCAL_APIC_BASE + reg as usize) as *mut u32;
    unsafe { write_port_u32(PortAddress::new(addr as u16), value) }
}

/// Initializes the local APIC.
pub unsafe fn init_local_apic() {
    log::info!("Initializing local APIC");

    // Mask all LVT entries
    unsafe {
        write_register(LocalApicRegister::LvtTimer, 0x10000);
        write_register(LocalApicRegister::LvtThermal, 0x10000);
        write_register(LocalApicRegister::LvtPmi, 0x10000);
        write_register(LocalApicRegister::LvtLint0, 0x10000);
        write_register(LocalApicRegister::LvtLint1, 0x10000);
        write_register(LocalApicRegister::LvtError, 0x10000);
    }

    // Set the spurious interrupt vector
    unsafe {
        write_register(LocalApicRegister::Sivr, 0xFF | (1 << 8));
    }

    // Clear the error status register
    unsafe {
        write_register(LocalApicRegister::Esr, 0);
    }

    // Acknowledge any pending interrupts
    unsafe {
        write_register(LocalApicRegister::Eoi, 0);
    }

    log::info!("Local APIC initialized");
}

/// Enables the local APIC.
pub unsafe fn enable() {
    unsafe {
        let sivr = read_register(LocalApicRegister::Sivr);
        write_register(LocalApicRegister::Sivr, sivr | (1 << 8));
    }
}

/// Disables the local APIC.
pub unsafe fn disable() {
    unsafe {
        let sivr = read_register(LocalApicRegister::Sivr);
        write_register(LocalApicRegister::Sivr, sivr & !(1 << 8));
    }
}

/// Sends an End of Interrupt (EOI) signal.
pub unsafe fn eoi() {
    unsafe {
        write_register(LocalApicRegister::Eoi, 0);
    }
}

/// Sends an IPI (Inter-Processor Interrupt).
///
/// # Safety
///
/// The caller must ensure that the APIC is initialized.
pub unsafe fn send_ipi(destination: u32, vector: u8, delivery_mode: DeliveryMode) {
    let icr_high = destination << 24;
    let icr_low = (delivery_mode as u32) << 8 | vector as u32;

    unsafe {
        write_register(LocalApicRegister::IcrHigh, icr_high);
        write_register(LocalApicRegister::IcrLow, icr_low);
    }
}

/// IPI delivery mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryMode {
    /// Fixed delivery mode.
    Fixed = 0b000,
    /// Lowest priority delivery mode.
    LowestPriority = 0b001,
    /// SMI (System Management Interrupt) delivery mode.
    Smi = 0b010,
    /// NMI (Non-Maskable Interrupt) delivery mode.
    Nmi = 0b100,
    /// INIT delivery mode.
    Init = 0b101,
    /// STARTUP delivery mode.
    StartUp = 0b110,
}

/// Returns the local APIC ID.
pub fn local_apic_id() -> u32 {
    unsafe { read_register(LocalApicRegister::Id) >> 24 }
}

/// Initializes the timer interrupt.
pub unsafe fn init_timer(vector: u8, divide: TimerDivide) {
    // Set the divide configuration
    unsafe {
        write_register(LocalApicRegister::TimerDivide, divide as u32);
    }

    // Set the LVT timer
    unsafe {
        write_register(LocalApicRegister::LvtTimer, vector as u32);
    }
}

/// Sets the timer initial count.
pub unsafe fn set_timer_count(count: u32) {
    unsafe {
        write_register(LocalApicRegister::TimerInitialCount, count);
    }
}

/// Reads the timer current count.
pub fn timer_current_count() -> u32 {
    unsafe { read_register(LocalApicRegister::TimerCurrentCount) }
}

/// Timer divide configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerDivide {
    /// Divide by 2.
    Div2 = 0b0000,
    /// Divide by 4.
    Div4 = 0b0001,
    /// Divide by 8.
    Div8 = 0b0010,
    /// Divide by 16.
    Div16 = 0b0011,
    /// Divide by 32.
    Div32 = 0b1000,
    /// Divide by 64.
    Div64 = 0b1001,
    /// Divide by 128.
    Div128 = 0b1010,
    /// Divide by 1.
    Div1 = 0b1011,
}
