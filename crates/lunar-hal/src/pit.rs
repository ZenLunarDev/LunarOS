//! PIT (Programmable Interval Timer) for x86_64.
//!
//! This module provides the PIT for system timing and delays.

#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]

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

    log::info!("PIT initialized at {} Hz", frequency);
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
