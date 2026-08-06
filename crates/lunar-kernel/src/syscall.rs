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

/// Syscall table entry.
#[derive(Debug, Clone, Copy)]
pub struct SyscallEntry {
    /// The handler function.
    pub handler: fn(SyscallArgs) -> SyscallReturn,
    /// The name of the syscall.
    pub name: &'static str,
}

static mut SYSCALL_TABLE: [Option<SyscallEntry>; MAX_SYSCALLS] = [None; MAX_SYSCALLS];

/// Initializes the system call interface.
pub fn init() {
    log::info!("System call interface initialized");

    // Register syscalls
    register_syscall(SyscallNumber::new(0), syscall_read, "read");
    register_syscall(SyscallNumber::new(1), syscall_write, "write");
    register_syscall(SyscallNumber::new(2), syscall_exit, "exit");
    register_syscall(SyscallNumber::new(3), syscall_yield, "yield");
    register_syscall(SyscallNumber::new(4), syscall_clone, "clone");
    register_syscall(SyscallNumber::new(5), syscall_waitpid, "waitpid");
    register_syscall(SyscallNumber::new(6), syscall_mmap, "mmap");
    register_syscall(SyscallNumber::new(7), syscall_munmap, "munmap");
    register_syscall(SyscallNumber::new(8), syscall_open, "open");
    register_syscall(SyscallNumber::new(9), syscall_close, "close");
    register_syscall(SyscallNumber::new(12), syscall_stat, "stat");
    register_syscall(SyscallNumber::new(15), syscall_mprotect, "mprotect");
}

/// Registers a syscall handler.
pub fn register_syscall(number: SyscallNumber, handler: fn(SyscallArgs) -> SyscallReturn, name: &'static str) {
    let num = number.as_usize();
    if num < MAX_SYSCALLS {
        unsafe {
            SYSCALL_TABLE[num] = Some(SyscallEntry { handler, name });
        }
    }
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
    let num = number.as_usize();
    if num >= MAX_SYSCALLS {
        return SyscallReturn::error(38); // ENOSYS
    }

    unsafe {
        if let Some(entry) = &SYSCALL_TABLE[num] {
            log::trace!("Syscall: {} ({}), args: {:x} {:x} {:x}", entry.name, num, args.arg0, args.arg1, args.arg2);
            (entry.handler)(args)
        } else {
            log::warn!("Unknown syscall: {}", num);
            SyscallReturn::error(38) // ENOSYS
        }
    }
}

fn syscall_read(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_write(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_exit(args: SyscallArgs) -> SyscallReturn {
    let code = args.arg0 as i32;
    log::info!("Process exited with code {}", code);
    SyscallReturn::ok(0)
}

fn syscall_yield(_args: SyscallArgs) -> SyscallReturn {
    crate::scheduler::yield_current_task();
    SyscallReturn::ok(0)
}

fn syscall_clone(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_waitpid(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_mmap(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_munmap(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_open(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_close(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_stat(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}

fn syscall_mprotect(_args: SyscallArgs) -> SyscallReturn {
    SyscallReturn::error(38) // ENOSYS
}
