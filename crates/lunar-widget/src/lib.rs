//! UI widget toolkit for LunarOS.
//!
//! This crate provides a set of UI widgets including buttons,
//! labels, text fields, checkboxes, radio buttons, sliders,
//! and other common controls.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Widget identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct WidgetId(pub u32);

impl WidgetId {
    /// Creates a new widget identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw widget ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Button widget.
pub struct Button {
    /// The widget ID.
    pub id: WidgetId,
    /// The button label.
    pub label: &'static str,
    /// Whether the button is enabled.
    pub enabled: bool,
}

/// Label widget.
pub struct Label {
    /// The widget ID.
    pub id: WidgetId,
    /// The label text.
    pub text: &'static str,
}

/// Text field widget.
pub struct TextField {
    /// The widget ID.
    pub id: WidgetId,
    /// The current text.
    pub text: &'static str,
    /// The maximum text length.
    pub max_length: usize,
}

/// Checkbox widget.
pub struct Checkbox {
    /// The widget ID.
    pub id: WidgetId,
    /// The checkbox label.
    pub label: &'static str,
    /// Whether the checkbox is checked.
    pub checked: bool,
}

/// Initializes the widget toolkit.
pub fn init() {
    log::info!("Widget toolkit initialized");
}