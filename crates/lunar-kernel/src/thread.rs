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

use alloc::vec::Vec;
use core::fmt;

use crate::process::Pid;
use crate::scheduler::Priority;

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
    pub pid: Pid,
    /// The thread name.
    pub name: &'static str,
    /// The thread stack pointer.
    pub stack_ptr: usize,
    /// The thread stack size.
    pub stack_size: usize,
    /// The thread state.
    pub state: ThreadState,
    /// The thread priority.
    pub priority: Priority,
    /// Whether the thread is detached.
    pub detached: bool,
}

/// Thread state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadState {
    /// Thread is running.
    Running,
    /// Thread is ready to run.
    Runnable,
    /// Thread is sleeping.
    Sleeping,
    /// Thread is blocked.
    Blocked,
    /// Thread has exited.
    Dead,
    /// Thread is being created.
    New,
}

impl Thread {
    /// Creates a new thread.
    pub const fn new(
        tid: Tid,
        pid: Pid,
        name: &'static str,
        stack_ptr: usize,
        stack_size: usize,
    ) -> Self {
        Self {
            tid,
            pid,
            name,
            stack_ptr,
            stack_size,
            state: ThreadState::New,
            priority: Priority::new(100),
            detached: false,
        }
    }
}

/// Thread table entry.
pub struct ThreadTableEntry {
    /// The thread.
    pub thread: Thread,
}

/// Thread table.
pub struct ThreadTable {
    /// The threads in the table.
    pub threads: Vec<Option<ThreadTableEntry>>,
    /// The next TID to allocate.
    pub next_tid: u32,
}

impl ThreadTable {
    /// Creates a new thread table.
    pub const fn new() -> Self {
        Self {
            threads: Vec::new(),
            next_tid: 1,
        }
    }

    /// Allocates a new TID.
    pub fn alloc_tid(&mut self) -> Tid {
        let tid = Tid::new(self.next_tid);
        self.next_tid += 1;
        tid
    }

    /// Adds a thread to the table.
    pub fn add_thread(&mut self, entry: ThreadTableEntry) -> Tid {
        let tid = self.alloc_tid();
        let mut thread = entry.thread;
        thread.tid = tid;
        self.threads.push(Some(ThreadTableEntry { thread }));
        tid
    }

    /// Removes a thread from the table.
    pub fn remove_thread(&mut self, tid: Tid) -> Option<ThreadTableEntry> {
        if let Some(pos) = self.threads.iter().position(|e| e.as_ref().map(|e| e.thread.tid == tid).unwrap_or(false)) {
            self.threads.remove(pos)
        } else {
            None
        }
    }

    /// Finds a thread by TID.
    pub fn find_thread(&self, tid: Tid) -> Option<&ThreadTableEntry> {
        self.threads.iter().find_map(|e| e.as_ref().and_then(|entry| {
            if entry.thread.tid == tid {
                Some(entry)
            } else {
                None
            }
        }))
    }

    /// Finds a thread by TID (mutable).
    pub fn find_thread_mut(&mut self, tid: Tid) -> Option<&mut ThreadTableEntry> {
        self.threads.iter_mut().find_map(|e| e.as_mut().and_then(|entry| {
            if entry.thread.tid == tid {
                Some(entry)
            } else {
                None
            }
        }))
    }
}

impl Default for ThreadTable {
    fn default() -> Self {
        Self::new()
    }
}

/// The global thread table.
static mut THREAD_TABLE: ThreadTable = ThreadTable::new();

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

    let pid = Pid::new(0);
    let tid = unsafe {
        THREAD_TABLE.alloc_tid()
    };

    let mut thread = Thread::new(
        tid,
        pid,
        name,
        0,
        0,
    );
    thread.detached = flags.contains(ThreadFlags::DETACHED);
    if flags.contains(ThreadFlags::REALTIME) {
        thread.priority = Priority::new(10);
    }

    unsafe {
        THREAD_TABLE.add_thread(ThreadTableEntry { thread });
    }

    log::info!("Created thread: {} (TID {})", name, tid.as_u32());
    Ok(tid)
}

/// Joins a thread.
pub fn join_thread(tid: Tid) -> Result<(), ()> {
    log::debug!("Joining thread {}", tid.as_u32());

    unsafe {
        if let Some(entry) = THREAD_TABLE.find_thread(tid) {
            if entry.thread.state == ThreadState::Dead {
                THREAD_TABLE.remove_thread(tid);
                Ok(())
            } else {
                Err(())
            }
        } else {
            Err(())
        }
    }
}
