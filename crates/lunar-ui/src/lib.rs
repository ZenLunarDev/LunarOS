//! UI framework for LunarOS.
//!
//! This crate provides the UI framework for LunarOS. It handles
//! layout management, event handling, and theming for the
//! desktop environment.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// UI layout direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutDirection {
    /// Horizontal layout.
    Horizontal,
    /// Vertical layout.
    Vertical,
}

/// UI alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// Align to the start.
    Start,
    /// Align to the center.
    Center,
    /// Align to the end.
    End,
}

/// UI event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiEvent {
    /// Mouse click event.
    Click,
    /// Mouse hover event.
    Hover,
    /// Key press event.
    KeyPress,
    /// Key release event.
    KeyRelease,
    /// Focus gained event.
    FocusGained,
    /// Focus lost event.
    FocusLost,
    /// Paint event.
    Paint,
}

/// Initializes the UI framework.
pub fn init() {
    log::info!("UI framework initialized");
}