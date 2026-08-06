//! Process management module.
//!
//! This module provides process creation, termination, and address
//! space management for LunarOS. It supports:
//! - Process creation and exec
//! - Address space isolation
//! - Process termination and cleanup
//! - Zombie process reaping
//! - Signal delivery
//!
//! # Design
//!
//! Each process has its own virtual address space, set of file
//! descriptors, and signal handlers. The kernel manages process
//! metadata in a process table and uses page tables for address
//! space isolation.

use alloc::vec::Vec;
use core::fmt;

use crate::scheduler::Priority;

/// Process identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Pid(pub u32);

impl Pid {
    /// Creates a new process identifier.
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the raw process ID.
    pub const fn as_u32(&self) -> u32 {
        self.0
    }
}

/// Process flags.
bitflags::bitflags! {
    /// Flags for process creation.
    pub struct ProcessFlags: u32 {
        /// Create a new process group.
        const NEW_PGID = 0x0001;
        /// Use the parent's process group.
        const PGID_INHERIT = 0x0002;
        /// Create a new session.
        const NEW_SESSION = 0x0004;
        /// Do not inherit parent's file descriptors.
        const CLOSE_FDS = 0x0008;
    }
}

/// Process priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessPriority {
    /// Real-time priority (highest).
    RealTime,
    /// High priority.
    High,
    /// Normal priority.
    Normal,
    /// Low priority.
    Low,
    /// Idle priority (lowest).
    Idle,
}

impl ProcessPriority {
    /// Converts to scheduler priority.
    pub fn to_priority(&self) -> Priority {
        match self {
            ProcessPriority::RealTime => Priority::new(10),
            ProcessPriority::High => Priority::new(50),
            ProcessPriority::Normal => Priority::new(100),
            ProcessPriority::Low => Priority::new(150),
            ProcessPriority::Idle => Priority::new(200),
        }
    }
}

/// Process metadata.
pub struct Process {
    /// The process ID.
    pub pid: Pid,
    /// The parent process ID.
    pub parent_pid: Pid,
    /// The process name.
    pub name: &'static str,
    /// The process priority.
    pub priority: ProcessPriority,
    /// The process flags.
    pub flags: ProcessFlags,
    /// The process exit code.
    pub exit_code: Option<i32>,
    /// The process state.
    pub state: ProcessState,
}

/// Process state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    /// Process is running.
    Running,
    /// Process is ready to run.
    Runnable,
    /// Process is sleeping.
    Sleeping,
    /// Process is blocked on I/O.
    Blocked,
    /// Process has exited.
    Zombie,
    /// Process is dead.
    Dead,
}

impl Process {
    /// Creates a new process.
    pub const fn new(
        pid: Pid,
        parent_pid: Pid,
        name: &'static str,
        priority: ProcessPriority,
        flags: ProcessFlags,
    ) -> Self {
        Self {
            pid,
            parent_pid,
            name,
            priority,
            flags,
            exit_code: None,
            state: ProcessState::Runnable,
        }
    }
}

/// Process table entry.
pub struct ProcessTableEntry {
    /// The process.
    pub process: Process,
    /// The address space.
    pub address_space: Option<()>,
}

/// Process table.
pub struct ProcessTable {
    /// The processes in the table.
    pub processes: Vec<Option<ProcessTableEntry>>,
    /// The next PID to allocate.
    pub next_pid: u32,
}

impl ProcessTable {
    /// Creates a new process table.
    pub const fn new() -> Self {
        Self {
            processes: Vec::new(),
            next_pid: 1,
        }
    }

    /// Allocates a new PID.
    pub fn alloc_pid(&mut self) -> Pid {
        let pid = Pid::new(self.next_pid);
        self.next_pid += 1;
        pid
    }

    /// Adds a process to the table.
    pub fn add_process(&mut self, entry: ProcessTableEntry) -> Pid {
        let pid = self.alloc_pid();
        let mut process = entry.process;
        process.pid = pid;
        self.processes.push(Some(ProcessTableEntry {
            process,
            address_space: entry.address_space,
        }));
        pid
    }

    /// Removes a process from the table.
    pub fn remove_process(&mut self, pid: Pid) -> Option<ProcessTableEntry> {
        if let Some(pos) = self.processes.iter().position(|e| e.as_ref().map(|e| e.process.pid == pid).unwrap_or(false)) {
            self.processes.remove(pos)
        } else {
            None
        }
    }

    /// Finds a process by PID.
    pub fn find_process(&self, pid: Pid) -> Option<&ProcessTableEntry> {
        self.processes.iter().find_map(|e| e.as_ref().and_then(|entry| {
            if entry.process.pid == pid {
                Some(entry)
            } else {
                None
            }
        }))
    }

    /// Finds a process by PID (mutable).
    pub fn find_process_mut(&mut self, pid: Pid) -> Option<&mut ProcessTableEntry> {
        self.processes.iter_mut().find_map(|e| e.as_mut().and_then(|entry| {
            if entry.process.pid == pid {
                Some(entry)
            } else {
                None
            }
        }))
    }
}

impl Default for ProcessTable {
    fn default() -> Self {
        Self::new()
    }
}

/// The global process table.
static mut PROCESS_TABLE: ProcessTable = ProcessTable::new();

/// Initializes the process subsystem.
pub fn init() {
    log::info!("Process subsystem initialized");
}

/// Creates a new process.
pub fn create_process(
    name: &'static str,
    flags: ProcessFlags,
) -> Result<Pid, ()> {
    log::debug!("Creating process: {}", name);

    let parent_pid = Pid::new(0);
    let pid = unsafe {
        PROCESS_TABLE.alloc_pid()
    };

    let process = Process::new(
        pid,
        parent_pid,
        name,
        ProcessPriority::Normal,
        flags,
    );

    unsafe {
        PROCESS_TABLE.add_process(ProcessTableEntry {
            process,
            address_space: None,
        });
    }

    log::info!("Created process: {} (PID {})", name, pid.as_u32());
    Ok(pid)
}

/// Terminates a process.
pub fn terminate_process(pid: Pid, exit_code: i32) -> Result<(), ()> {
    log::debug!("Terminating process {}", pid.as_u32());

    unsafe {
        if let Some(entry) = PROCESS_TABLE.find_process_mut(pid) {
            entry.process.state = ProcessState::Zombie;
            entry.process.exit_code = Some(exit_code);
            log::info!("Process {} terminated with exit code {}", pid.as_u32(), exit_code);
            Ok(())
        } else {
            log::warn!("Process {} not found", pid.as_u32());
            Err(())
        }
    }
}

/// Waits for a process to exit.
pub fn waitpid(pid: Pid) -> Result<i32, ()> {
    log::debug!("Waiting for process {}", pid.as_u32());

    unsafe {
        if let Some(entry) = PROCESS_TABLE.find_process(pid) {
            if entry.process.state == ProcessState::Zombie {
                let exit_code = entry.process.exit_code.unwrap_or(0);
                PROCESS_TABLE.remove_process(pid);
                Ok(exit_code)
            } else {
                Err(())
            }
        } else {
            Err(())
        }
    }
}
