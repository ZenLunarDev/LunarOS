//! System call interface module.
//!
//! This module provides the system call interface between user-space
//! applications and the kernel. It handles syscall entry, argument
//! validation, and dispatch to the appropriate kernel service.
//!
//! # Design
//!
//! System calls are invoked using the `syscall` instruction on x86_64
//! or `svc` instruction on ARM64. The kernel saves the user-space
//! register state, validates the syscall number and arguments,
//! dispatches to the handler, and restores the register state.
//!
//! # Syscall Numbering
//!
//! Syscall numbers are assigned per-architecture in a centralized
//! header file. Each syscall handler receives the register state
//! and returns the result in the appropriate register.

use core::fmt;

/// The maximum number of supported syscalls.
pub const MAX_SYSCALLS: usize = 512;

/// Syscall number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct SyscallNumber(pub usize);

impl SyscallNumber {
    /// Creates a new syscall number.
    pub const fn new(num: usize) -> Self {
        Self(num)
    }

    /// Returns the raw syscall number.
    pub const fn as_usize(&self) -> usize {
        self.0
    }
}

/// Syscall arguments.
#[derive(Debug, Clone, Copy)]
pub struct SyscallArgs {
    /// The first argument.
    pub arg0: usize,
    /// The second argument.
    pub arg1: usize,
    /// The third argument.
    pub arg2: usize,
    /// The fourth argument.
    pub arg3: usize,
    /// The fifth argument.
    pub arg4: usize,
    /// The sixth argument.
    pub arg5: usize,
}

impl SyscallArgs {
    /// Creates a new syscall arguments structure.
    pub const fn new(
        arg0: usize,
        arg1: usize,
        arg2: usize,
        arg3: usize,
        arg4: usize,
        arg5: usize,
    ) -> Self {
        Self {
            arg0,
            arg1,
            arg2,
            arg3,
            arg4,
            arg5,
        }
    }
}

/// Syscall return value.
#[derive(Debug, Clone, Copy)]
pub struct SyscallReturn {
    /// The return value.
    pub value: usize,
    /// Whether the syscall was successful.
    pub success: bool,
}

impl SyscallReturn {
    /// Creates a successful syscall return.
    pub const fn ok(value: usize) -> Self {
        Self { value, success: true }
    }

    /// Creates an error syscall return.
    pub const fn error(err: usize) -> Self {
        Self { value: err, success: false }
    }
}

/// Initializes the system call interface.
pub fn init() {
    log::info!("System call interface initialized");
}

/// Handles a system call entry.
///
/// # Safety
///
/// This function is called from interrupt context with user-space
/// registers saved on the stack. It must not access user-space
/// memory without proper validation.
pub unsafe fn handle_syscall(
    number: SyscallNumber,
    args: SyscallArgs,
) -> SyscallReturn {
    match number.as_usize() {
        0 => syscall_read(args),
        1 => syscall_write(args),
        2 => syscall_exit(args),
        3 => syscall_yield(args),
        4 => syscall_clone(args),
        5 => syscall_waitpid(args),
        6 => syscall_mmap(args),
        7 => syscall_munmap(args),
        8 => syscall_open(args),
        9 => syscall_close(args),
        10 => syscall_read(args),
        11 => syscall_write(args),
        12 => syscall_stat(args),
        13 => syscall_fstat(args),
        14 => syscall_lseek(args),
        15 => syscall_mprotect(args),
        16 => syscall_prctl(args),
        _ => SyscallReturn::error(38), // ENOSYS
    }
}

fn syscall_read(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_write(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_exit(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::ok(0)
}

fn syscall_yield(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::ok(0)
}

fn syscall_clone(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_waitpid(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_mmap(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_munmap(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_open(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_close(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_stat(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_fstat(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_lseek(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_mprotect(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}

fn syscall_prctl(args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38)
}