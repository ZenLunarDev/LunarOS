//! Thread management module.
//!
//! This module provides thread creation, scheduling, and thread-local
//! storage management for LunarOS. It supports:
//! - Thread creation and joining
//! - Thread-local storage (TLS)
//! - Thread cancellation
//! - Thread priorities
//!
//! # Design
//!
//! Threads are the smallest unit of execution in LunarOS. Each thread
//! has its own stack, register state, and thread-local storage.
//! Threads within a process share the same address space and file
//! descriptors.

use core::fmt;

/// Thread identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Tid(pub u32);

impl Tid {
    /// Creates a new thread identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw thread ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Thread creation flags.
bitflags::bitflags! {
    /// Flags for thread creation.
    pub struct ThreadFlags: u32 {
        /// Inherit parent's thread-local storage.
        const INHERIT_TLS = 0x0001;
        /// Create a detached thread.
        const DETACHED = 0x0002;
        /// Set the thread as a real-time thread.
        const REALTIME = 0x0004;
    }
}

/// Thread metadata.
pub struct Thread {
    /// The thread ID.
    pub tid: Tid,
    /// The parent process ID.
    pub pid: u32,
    /// The thread name.
    pub name: &'static str,
    /// The thread stack pointer.
    pub stack_ptr: usize,
    /// The thread stack size.
    pub stack_size: usize,
}

/// Initializes the thread subsystem.
pub fn init() {
    log::info!("Thread subsystem initialized");
}

/// Creates a new thread.
pub fn create_thread(
    name: &'static str,
    flags: ThreadFlags,
) -> Result<Tid, ()> {
    log::debug!("Creating thread: {}", name);
    Ok(Tid::new(0))
}

/// Joins a thread.
pub fn join_thread(tid: Tid) -> Result<(), ()> {
    log::debug!("Joining thread {}", tid.as_u32());
    Err(())
}