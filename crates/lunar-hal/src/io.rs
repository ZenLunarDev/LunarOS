//! I/O port operations for x86_64.
//!
//! This module provides low-level I/O port read and write
//! operations using the x86 `in` and `out` instructions.
//! These operations are unsafe because they directly access
//! hardware I/O ports.

use crate::PortAddress;

/// Reads a byte from an I/O port.
pub unsafe fn read_port_u8(port: PortAddress) -> u8 {
    let mut val: u8;
    unsafe {
        core::arch::asm!("in al, dx", out("al") val, in("dx") port.0, options(nostack));
    }
    val
}

/// Writes a byte to an I/O port.
pub unsafe fn write_port_u8(port: PortAddress, value: u8) {
    unsafe {
        core::arch::asm!("out dx, al", in("dx") port.0, in("al") value, options(nostack));
    }
}

/// Reads a 16-bit value from an I/O port.
pub unsafe fn read_port_u16(port: PortAddress) -> u16 {
    let mut val: u16;
    unsafe {
        core::arch::asm!("in ax, dx", out("ax") val, in("dx") port.0, options(nostack));
    }
    val
}

/// Writes a 16-bit value to an I/O port.
pub unsafe fn write_port_u16(port: PortAddress, value: u16) {
    unsafe {
        core::arch::asm!("out dx, ax", in("dx") port.0, in("ax") value, options(nostack));
    }
}

/// Reads a 32-bit value from an I/O port.
pub unsafe fn read_port_u32(port: PortAddress) -> u32 {
    let mut val: u32;
    unsafe {
        core::arch::asm!("in eax, dx", out("eax") val, in("dx") port.0, options(nostack));
    }
    val
}

/// Writes a 32-bit value to an I/O port.
pub unsafe fn write_port_u32(port: PortAddress, value: u32) {
    unsafe {
        core::arch::asm!("out dx, eax", in("dx") port.0, in("eax") value, options(nostack));
    }
}