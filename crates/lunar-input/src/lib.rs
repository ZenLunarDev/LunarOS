//! Input device handling for LunarOS.
//!
//! This crate provides input device handling including
//! keyboard, mouse, touchpad, and gamepad support.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct KeyCode(pub u32);

impl KeyCode {
    /// Creates a new key code.
    pub const fn new(code: u32) -> Self {
        Self(code)
    }

    /// Returns the raw key code.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    /// Left mouse button.
    Left,
    /// Right mouse button.
    Right,
    /// Middle mouse button.
    Middle,
    /// Extra button 1.
    Extra1,
    /// Extra button 2.
    Extra2,
}

/// Input event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    /// Key press event.
    KeyPress(KeyCode),
    /// Key release event.
    KeyRelease(KeyCode),
    /// Mouse move event.
    MouseMove {
        /// The x coordinate.
        x: i32,
        /// The y coordinate.
        y: i32,
    },
    /// Mouse button press event.
    MouseButtonPress(MouseButton),
    /// Mouse button release event.
    MouseButtonRelease(MouseButton),
    /// Mouse scroll event.
    MouseScroll {
        /// Horizontal scroll delta.
        delta_x: i32,
        /// Vertical scroll delta.
        delta_y: i32,
    },
}

/// Initializes the input subsystem.
pub fn init() {
    log::info!("Input subsystem initialized");
}

/// Polls for input events.
pub fn poll_event() -> Option<InputEvent> {
    None
}