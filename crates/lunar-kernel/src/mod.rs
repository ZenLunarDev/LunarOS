//! LunarOS Kernel
//!
//! The kernel is the core of the LunarOS operating system. It provides
//! process management, memory management, scheduling, system calls,
//! interrupt handling, and driver framework integration.
//!
//! # Architecture
//!
//! The kernel is organized into the following subsystems:
//!
//! | Module | Description |
//! |--------|-------------|
//! | `scheduler` | Preemptive priority-based task scheduling |
//! | `syscall` | System call interface for user-kernel communication |
//! | `interrupt` | Hardware and software interrupt handling |
//! | `ipc` | Inter-process communication primitives |
//! | `process` | Process creation, termination, and address spaces |
//! | `thread` | Thread management and thread-local storage |
//! | `driver` | Modular driver framework |
//! | `log` | Kernel logging and debugging |
//! | `panic` | Kernel panic handling and crash dumps |
//!
//! # Initialization
//!
//! The kernel is initialized by calling `kernel::init()` during the
//! boot process. This function sets up all core subsystems in the
//! correct order.
//!
//! # Safety
//!
//! The kernel operates at privilege level 0 (ring 0) and has full
//! access to hardware. All unsafe operations are carefully documented
//! and isolated to specific modules.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]

pub mod scheduler;
pub mod syscall;
pub mod interrupt;
pub mod ipc;
pub mod process;
pub mod thread;
pub mod driver;
pub mod log;
pub mod panic;