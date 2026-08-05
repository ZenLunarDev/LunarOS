//! File explorer for LunarOS.
//!
//! This crate provides a file explorer with tree view,
//! search, and file management capabilities.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// File explorer view mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    /// Tree view.
    Tree,
    /// List view.
    List,
    /// Icon view.
    Icon,
}

/// Initializes the file explorer.
pub fn init() {
    log::info!("File explorer initialized");
}