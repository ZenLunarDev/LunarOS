//! High-resolution timer for x86_64.
//!
//! This module provides timer services using the APIC timer
//! and the PIT (Programmable Interval Timer) as fallback.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

use lunar_arch::x86_64;

/// Timer frequency in Hz (100 Hz = 10ms period).
pub const TIMER_FREQUENCY: u64 = 100;

/// Initializes the timer.
pub unsafe fn init() {
    // log::info!("Initializing timer at {} Hz", TIMER_FREQUENCY);
    unsafe { pit::init_pit(TIMER_FREQUENCY); }
}

/// Returns the current tick count.
pub fn ticks() -> u64 {
    pit::read_pit_counter()
}

/// Busy-waits for the given number of milliseconds.
pub fn sleep_ms(ms: u64) {
    let target = ticks() + (ms * TIMER_FREQUENCY) / 1000;
    while ticks() < target {
        x86_64::halt();
    }
}

/// Busy-waits for the given number of microseconds.
pub fn sleep_us(us: u64) {
    let target = ticks() + (us * TIMER_FREQUENCY) / 1_000_000;
    while ticks() < target {
        x86_64::halt();
    }
}

/// PIT (Programmable Interval Timer) module.
pub mod pit {
    use crate::{PortAddress, read_port_u8, write_port_u8};

    /// PIT channel 0 data port.
    const PIT_CHANNEL0: u16 = 0x40;
    /// PIT command port.
    const PIT_COMMAND: u16 = 0x43;

    /// PIT command: channel 0, lobyte/hibyte, rate generator.
    const PIT_CMD_CHANNEL0: u8 = 0x36;

    /// Current PIT counter value.
    static mut PIT_COUNTER: u64 = 0;
    /// PIT frequency.
    static mut PIT_FREQUENCY: u64 = 0;

    /// Initializes the PIT at the given frequency.
    pub unsafe fn init_pit(frequency: u64) {
        unsafe {
            PIT_FREQUENCY = frequency;
            PIT_COUNTER = 0;
        }

        let divisor = (1193182 / frequency as u32) as u16;

        unsafe {
            write_port_u8(PortAddress::new(PIT_COMMAND), PIT_CMD_CHANNEL0);
            write_port_u8(PortAddress::new(PIT_CHANNEL0), (divisor & 0xFF) as u8);
            write_port_u8(PortAddress::new(PIT_CHANNEL0), ((divisor >> 8) & 0xFF) as u8);
        }

        // log::info!("PIT initialized at {} Hz", frequency);
    }

    /// Reads the PIT counter.
    pub fn read_pit_counter() -> u64 {
        let mut counter: u16;
        unsafe {
            write_port_u8(PortAddress::new(PIT_COMMAND), 0x00);
            counter = read_port_u8(PortAddress::new(PIT_CHANNEL0)) as u16;
            counter |= (read_port_u8(PortAddress::new(PIT_CHANNEL0)) as u16) << 8;
        }
        let frequency = unsafe { PIT_FREQUENCY };
        let ticks = (1193182 - counter as u32) as u64;
        (ticks * frequency) / 1193182
    }

    /// Returns the PIT frequency.
    pub fn frequency() -> u64 {
        unsafe { PIT_FREQUENCY }
    }
}

/// APIC timer module.
pub mod apic_timer {
    use crate::apic;

    /// APIC timer divide configuration.
    pub const APIC_TIMER_DIVIDE: apic::TimerDivide = apic::TimerDivide::Div16;

    /// Initializes the APIC timer.
    pub unsafe fn init(vector: u8) {
        unsafe {
            apic::init_timer(vector, APIC_TIMER_DIVIDE);
        }
    }

    /// Sets the timer count.
    pub unsafe fn set_count(count: u32) {
        unsafe {
            apic::set_timer_count(count);
        }
    }

    /// Reads the current timer count.
    pub fn current_count() -> u32 {
        apic::timer_current_count()
    }
}
