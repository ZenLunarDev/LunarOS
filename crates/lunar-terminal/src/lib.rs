//! Terminal emulator for LunarOS.
//!
//! This crate provides a terminal emulator with VT100/ANSI
//! escape sequence support for the LunarOS desktop environment.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Terminal color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct TerminalColor(pub u8);

impl TerminalColor {
    /// Creates a new terminal color.
    pub const fn new(color: u8) -> Self {
        Self(color)
    }
}

/// Terminal cursor position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorPosition {
    /// The row.
    pub row: u32,
    /// The column.
    pub column: u32,
}

/// Initializes the terminal emulator.
pub fn init() {
    log::info!("Terminal emulator initialized");
}