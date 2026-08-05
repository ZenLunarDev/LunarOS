# LunarOS Kernel

## Overview

The kernel is the core of the LunarOS operating system. It provides process management, memory management, scheduling, system calls, interrupt handling, and driver framework integration.

## Kernel Subsystems

### Scheduler

The scheduler implements preemptive priority-based multitasking with support for SMP (symmetric multiprocessing) and real-time scheduling policies.

**Features:**
- Priority-based scheduling (0-255)
- Multiple scheduling policies: FIFO, Round-Robin, Deadline
- Per-CPU runqueues for lockless scheduling
- Load balancing across CPU cores
- Real-time scheduling support

### System Calls

The system call interface provides the communication channel between user-space applications and the kernel.

**Features:**
- `syscall` instruction (x86_64) / `svc` instruction (ARM64)
- Argument validation
- Syscall dispatch table
- Support for 512+ syscalls

**Syscall Categories:**
- Process management (fork, exec, exit, waitpid)
- Memory management (mmap, munmap, mprotect)
- File operations (open, close, read, write, lseek, stat)
- IPC (message send/receive, shared memory)
- Scheduling (yield, nice, setpriority)
- Security (capability management)

### Interrupt Handling

The interrupt subsystem handles hardware and software interrupts.

**Features:**
- IDT (x86_64) / Vector Table (ARM64)
- Interrupt controller support (PIC, APIC, GIC)
- Deferred work dispatch
- Interrupt masking and prioritization

### IPC

The IPC subsystem provides inter-process communication mechanisms.

**Features:**
- Named ports for message passing
- Message queues
- Shared memory regions
- Signals and notifications
- Eventfd and event channels

### Process Management

The process subsystem manages process creation, termination, and address spaces.

**Features:**
- Process creation and exec
- Address space isolation via page tables
- Process termination and cleanup
- Zombie process reaping
- Signal delivery

### Thread Management

The thread subsystem manages thread creation, scheduling, and TLS.

**Features:**
- Thread creation and joining
- Thread-local storage (TLS)
- Thread cancellation
- Thread priorities

### Driver Framework

The driver framework provides modular driver loading and management.

**Features:**
- Driver registration and matching
- Device enumeration and hotplug
- Driver lifecycle management
- Device tree integration

## Kernel Initialization Order

1. Memory manager
2. Interrupt controllers
3. Scheduler
4. IPC system
5. Driver framework
6. Process management
7. Thread management
8. Logging system

## Safety

The kernel operates at privilege level 0 (ring 0) and has full access to hardware. All unsafe operations are carefully documented and isolated to specific modules. The kernel uses Rust's type system and ownership model to prevent entire classes of bugs at compile time.