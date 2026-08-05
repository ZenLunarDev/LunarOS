//! Serial port (COM1) driver for x86_64.
//!
//! This module provides initialization and output
//! for the COM1 serial port (UART16550) at I/O port
//! 0x3F8. This is the primary serial console for
//! LunarOS and is used for early boot logging and
//! kernel debugging output.
//!
//! # UART16550 Registers
//!
//! | Port Offset | Register | Description |
//! |-------------|----------|-------------|
//! | 0 | RBR/THR/RBR | Receive/transmit buffer |
//! | 1 | IER | Interrupt enable register |
//! | 2 | IIR/FCR | Interrupt identification / FIFO control |
//! | 3 | LCR | Line control register |
//! | 4 | MCR | Modem control register |
//! | 5 | LSR | Line status register |
//! | 6 | MSR | Modem status register |
//! | 7 | SCR | Scratch register |

use crate::{PortAddress, read_port_u8, write_port_u8};

/// COM1 base I/O port address.
const COM1_BASE: u16 = 0x3F8;

/// Line Status Register bit: Transmit Holding Register Empty.
const LSR_THRE: u8 = 0x20;

/// Initializes the COM1 serial port for 115200 baud,
/// 8N1, no parity, 1 stop bit.
pub unsafe fn init() {
    let base = PortAddress::new(COM1_BASE);

    // Disable all interrupts
    unsafe { write_port_u8(PortAddress::new(base.0 + 1), 0x00); }

    // Enable DLAB (set baud rate divisor)
    let lcr = unsafe { read_port_u8(PortAddress::new(base.0 + 3)) };
    unsafe { write_port_u8(PortAddress::new(base.0 + 3), lcr | 0x80); }

    // Set divisor to 1 (115200 baud)
    unsafe { write_port_u8(PortAddress::new(base.0 + 0), 0x01); }
    unsafe { write_port_u8(PortAddress::new(base.0 + 1), 0x00); }

    // 8 bits, no parity, 1 stop bit
    unsafe { write_port_u8(PortAddress::new(base.0 + 3), 0x03); }

    // Enable FIFO, clear RX/TX queues
    unsafe { write_port_u8(PortAddress::new(base.0 + 2), 0xC7); }

    // Set DTR, RTS, OUT2
    unsafe { write_port_u8(PortAddress::new(base.0 + 4), 0x0B); }
}

/// Writes a single byte to the COM1 transmit buffer.
///
/// Blocks until the transmit holding register is empty.
pub unsafe fn write_byte(byte: u8) {
    let base = PortAddress::new(COM1_BASE);

    // Wait until THR is empty
    loop {
        let lsr = unsafe { read_port_u8(PortAddress::new(base.0 + 5)) };
        if (lsr & LSR_THRE) != 0 {
            break;
        }
    }

    unsafe { write_port_u8(PortAddress::new(base.0 + 0), byte); }
}

/// Writes a string to the COM1 serial port.
pub unsafe fn write_str(s: &str) {
    for byte in s.bytes() {
        if byte == b'\n' {
            unsafe { write_byte(b'\r'); }
        }
        unsafe { write_byte(byte); }
    }
}