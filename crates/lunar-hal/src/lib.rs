//! Hardware Abstraction Layer (HAL) for LunarOS.
//!
//! The HAL provides a platform-independent interface for hardware
//! operations. It abstracts away architecture-specific details
//! so that drivers and kernel subsystems can be written once
//! and work across all supported architectures.
//!
//! # Modules
//!
//! | Module | Description |
//! |--------|-------------|
//! | `io` | Port I/O and memory-mapped I/O |
//! | `irq` | Interrupt request management |
//! | `timer` | High-resolution timer |
//! | `pci` | PCI configuration space access |
//! | `mmio` | Memory-mapped I/O operations |
//! | `serial` | Serial port communication |
//! | `pIT` | Programmable interval timer |
//! | `apic` | Advanced Programmable Interrupt Controller |
//!
//! # Design
//!
//! The HAL uses trait-based abstractions to provide platform-independent
//! interfaces. Each trait defines the operations that must be implemented
//! for a specific architecture, and the actual implementation is provided
//! by architecture-specific modules.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

pub mod io;
pub mod irq;
pub mod timer;
pub mod pci;
pub mod mmio;
pub mod serial;
pub mod pit;
pub mod apic;

/// I/O port address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct PortAddress(pub u16);

impl PortAddress {
    /// Creates a new I/O port address.
    pub const fn new(addr: u16) -> Self {
        Self(addr)
    }

    /// Returns the raw port address.
    pub const fn as_u16(&self) -> u16 {
        self.0
    }
}

/// Reads a byte from an I/O port.
pub unsafe fn read_port_u8(port: PortAddress) -> u8 {
    unsafe { io::read_port_u8(port) }
}

/// Writes a byte to an I/O port.
pub unsafe fn write_port_u8(port: PortAddress, value: u8) {
    unsafe { io::write_port_u8(port, value) }
}

/// Reads a 16-bit value from an I/O port.
pub unsafe fn read_port_u16(port: PortAddress) -> u16 {
    unsafe { io::read_port_u16(port) }
}

/// Writes a 16-bit value to an I/O port.
pub unsafe fn write_port_u16(port: PortAddress, value: u16) {
    unsafe { io::write_port_u16(port, value) }
}

/// Reads a 32-bit value from an I/O port.
pub unsafe fn read_port_u32(port: PortAddress) -> u32 {
    unsafe { io::read_port_u32(port) }
}

/// Writes a 32-bit value to an I/O port.
pub unsafe fn write_port_u32(port: PortAddress, value: u32) {
    unsafe { io::write_port_u32(port, value) }
}

/// Initializes the HAL.
pub unsafe fn init() {
    unsafe { serial::init(); }
}