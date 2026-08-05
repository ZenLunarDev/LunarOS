//! User session management for LunarOS.
//!
//! This crate provides user session management including
//! session creation, termination, and session daemon support.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

use core::fmt;

/// Session identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct SessionId(pub u32);

impl SessionId {
    /// Creates a new session identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw session ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Session type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionType {
    /// Desktop session.
    Desktop,
    /// TTY session.
    Tty,
    /// Remote session.
    Remote,
}

/// Initializes the session manager.
pub fn init() {
    log::info!("Session manager initialized");
}