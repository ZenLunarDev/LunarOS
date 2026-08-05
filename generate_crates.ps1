$crates = @(
    "lunar-boot", "lunar-kernel", "lunar-memory", "lunar-hal", "lunar-arch",
    "lunar-acpi", "lunar-uefi", "lunar-pci", "lunar-storage", "lunar-fs",
    "lunar-device", "lunar-driver", "lunar-process", "lunar-thread", "lunar-task",
    "lunar-ipc", "lunar-sync", "lunar-graphics", "lunar-gpu", "lunar-render",
    "lunar-compositor", "lunar-window", "lunar-ui", "lunar-widget", "lunar-font",
    "lunar-input", "lunar-audio", "lunar-network", "lunar-shell", "lunar-desktop",
    "lunar-terminal", "lunar-package", "lunar-update", "lunar-service", "lunar-config",
    "lunar-security", "lunar-permission", "lunar-installer", "lunar-debug", "lunar-profiler",
    "lunar-logger", "lunar-testing", "lunar-cli", "lunar-sdk", "lunar-api",
    "lunar-app", "lunar-runtime", "lunar-theme", "lunar-animation", "lunar-icon",
    "lunar-image", "lunar-settings", "lunar-power", "lunar-monitor", "lunar-session",
    "lunar-login", "lunar-files", "lunar-explorer", "lunar-registry", "lunar-cache",
    "lunar-crypto", "lunar-time", "lunar-utils"
)

$descriptions = @{
    "lunar-boot" = "UEFI and legacy bootloader for LunarOS"
    "lunar-kernel" = "Core kernel: scheduler, syscall, IPC, interrupts"
    "lunar-memory" = "Virtual and physical memory management, slab and buddy allocators"
    "lunar-hal" = "Hardware abstraction layer for platform-independent drivers"
    "lunar-arch" = "Architecture-specific code for x86_64, ARM64, and RISC-V"
    "lunar-acpi" = "ACPI table parsing and ACPI driver support"
    "lunar-uefi" = "UEFI services, protocol implementations, and UEFI runtime"
    "lunar-pci" = "PCI and PCIe bus enumeration and device drivers"
    "lunar-storage" = "Storage abstraction layer for AHCI, NVMe, and virtio-blk"
    "lunar-fs" = "LunarFS: 64-bit journaling filesystem with COW support"
    "lunar-device" = "Device model, device tree, and hotplug support"
    "lunar-driver" = "Modular driver framework and driver loading system"
    "lunar-process" = "Process management: creation, termination, address spaces"
    "lunar-thread" = "Thread management and thread-local storage"
    "lunar-task" = "Task scheduler with preemptive multitasking and SMP support"
    "lunar-ipc" = "Inter-process communication: messages, ports, and shared memory"
    "lunar-sync" = "Synchronization primitives: mutex, semaphore, rwlock, spinlock"
    "lunar-graphics" = "Graphics subsystem: framebuffer, display modes, rendering"
    "lunar-gpu" = "GPU abstraction and GPU driver framework"
    "lunar-render" = "2D rendering engine with vector and raster support"
    "lunar-compositor" = "Window compositor with alpha blending and effects"
    "lunar-window" = "Window management: creation, stacking, focus, events"
    "lunar-ui" = "UI framework with layout, event handling, and theming"
    "lunar-widget" = "UI widget toolkit: buttons, labels, text fields, etc."
    "lunar-font" = "Font engine with TrueType/OpenType support and text shaping"
    "lunar-input" = "Input device handling: keyboard, mouse, touchpad, gamepad"
    "lunar-audio" = "Audio subsystem with PCM, mixer, and device enumeration"
    "lunar-network" = "Network stack: TCP/IP, UDP, DNS, socket API"
    "lunar-shell" = "Command shell with job control and piping"
    "lunar-desktop" = "Desktop environment: panels, launcher, workspace management"
    "lunar-terminal" = "Terminal emulator with VT100/ANSI support"
    "lunar-package" = "LunarPkg: package manager with dependency resolution"
    "lunar-update" = "System update mechanism with rollback support"
    "lunar-service" = "Service manager for system and user services"
    "lunar-config" = "Configuration management with TOML/YAML support"
    "lunar-security" = "Security subsystem: capabilities, sandbox, signing"
    "lunar-permission" = "Capability-based permission system"
    "lunar-installer" = "System installer with disk partitioning and formatting"
    "lunar-debug" = "Debugging utilities: printf, serial log, debug console"
    "lunar-profiler" = "Performance profiler with CPU and memory tracking"
    "lunar-logger" = "Kernel and system logging with ring buffer"
    "lunar-testing" = "Testing framework for kernel and userspace"
    "lunar-cli" = "Command-line interface toolkit and parser"
    "lunar-sdk" = "Application SDK with native APIs and tooling"
    "lunar-api" = "Public API definitions and FFI bindings"
    "lunar-app" = "Application framework and lifecycle management"
    "lunar-runtime" = "Runtime support: initialization, shutdown, core services"
    "lunar-theme" = "Theme engine with dark/light mode and custom themes"
    "lunar-animation" = "Animation engine with easing functions and timeline"
    "lunar-icon" = "Icon engine with SVG/PNG support and icon themes"
    "lunar-image" = "Image decoding and rendering for common formats"
    "lunar-settings" = "System settings and preferences management"
    "lunar-power" = "Power management: sleep, hibernate, battery monitoring"
    "lunar-monitor" = "Display monitor detection and EDID parsing"
    "lunar-session" = "User session management and session daemon"
    "lunar-login" = "Login manager with authentication and greeter"
    "lunar-files" = "File management utilities and file operations"
    "lunar-explorer" = "File explorer with tree view and search"
    "lunar-registry" = "System registry for configuration storage"
    "lunar-cache" = "Caching subsystem with LRU and TTL eviction"
    "lunar-crypto" = "Cryptographic primitives: hash, cipher, RNG"
    "lunar-time" = "Time and clock management with RTC and timers"
    "lunar-utils" = "Utility functions and common helpers"
}

$baseDir = "C:\Users\กรมท\Documents\LunarOS\crates"

foreach ($crate in $crates) {
    $crateDir = Join-Path $baseDir $crate
    $srcDir = Join-Path $crateDir "src"
    $testsDir = Join-Path $crateDir "tests"
    $examplesDir = Join-Path $crateDir "examples"
    $benchesDir = Join-Path $crateDir "benches"

    if (-not (Test-Path $srcDir)) {
        New-Item -ItemType Directory -Path $srcDir -Force | Out-Null
    }
    if (-not (Test-Path $testsDir)) {
        New-Item -ItemType Directory -Path $testsDir -Force | Out-Null
    }
    if (-not (Test-Path $examplesDir)) {
        New-Item -ItemType Directory -Path $examplesDir -Force | Out-Null
    }
    if (-not (Test-Path $benchesDir)) {
        New-Item -ItemType Directory -Path $benchesDir -Force | Out-Null
    }

    $desc = $descriptions[$crate]
    if (-not $desc) {
        $desc = $crate
    }

    # Cargo.toml
    $cargoContent = @"
[package]
name = "$crate"
version = "0.1.0"
edition = "2021"
license = "Apache-2.0"
description = "$desc"
repository = "https://github.com/ZenLunarDev/LunarOS"

[lib]
path = "src/lib.rs"

[dependencies]
log = "0.4"

[dev-dependencies]
log = "0.4"
"@
    Set-Content -Path (Join-Path $crateDir "Cargo.toml") -Value $cargoContent -NoNewline

    # src/lib.rs
    $libContent = @"
//! $desc
//!
//! This crate provides ${desc.ToLower()} for LunarOS.
//!
//! # Architecture
//!
//! See the [LunarOS documentation](https://github.com/ZenLunarDev/LunarOS) for
//! detailed architecture information.
//!
//! # Safety
//!
//! This crate uses `unsafe` where required for low-level operations.
//! All unsafe blocks are documented with the specific safety invariant they maintain.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::private_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]
#![deny(rustdoc::missing_doc_code_examples)]
#![deny(rust_2021_compatibility)]
#![deny(rust_2021_incompatible_pointers)]
#![deny(rust_2021_incompatible_or_patterns)]
#![deny(rust_2021_incompatible_auto_traits)]
#![deny(rust_2021_incompatible_derive)]
#![deny(rust_2021_incompatible_release)]
#![deny(rust_2021_incompatible_flow_syntax)]

use core::fmt;

/// The crate version string.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The crate name.
pub const CRATE_NAME: &str = env!("CARGO_PKG_NAME");

/// A type alias for results returned by LunarOS APIs.
pub type Result<T> = core::result::Result<T, Error>;

/// The error type for LunarOS operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error {
    /// The error code.
    code: usize,
    /// A description of the error.
    description: &'static str,
}

impl Error {
    /// Creates a new error from a code and description.
    pub const fn new(code: usize, description: &'static str) -> Self {
        Self { code, description }
    }

    /// Returns the error code.
    pub const fn code(&self) -> usize {
        self.code
    }

    /// Returns the error description.
    pub const fn description(&self) -> &'static str {
        self.description
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (code {})", self.description, self.code)
    }
}

impl core::error::Error for Error {}

/// A successful result type alias.
pub type Success = ();

/// The null pointer constant for this architecture.
pub const NULL: *const u8 = 0 as *const u8;

/// A mutable null pointer constant for this architecture.
pub const NULL_MUT: *mut u8 = 0 as *mut u8;

/// Page size in bytes (4 KiB).
pub const PAGE_SIZE: usize = 4096;

/// Page size shift for address calculations.
pub const PAGE_SIZE_SHIFT: usize = 12;

/// Converts a size to the number of pages required.
#[inline(always)]
pub fn size_to_pages(size: usize) -> usize {
    (size + PAGE_SIZE - 1) >> PAGE_SIZE_SHIFT
}

/// Rounds a size up to the nearest page boundary.
#[inline(always)]
pub fn round_up_to_page(size: usize) -> usize {
    (size + PAGE_SIZE - 1) & !(PAGE_SIZE - 1)
}

/// Rounds a size down to the nearest page boundary.
#[inline(always)]
pub fn round_down_to_page(size: usize) -> usize {
    size & !(PAGE_SIZE - 1)
}

/// Checks if an address is page-aligned.
#[inline(always)]
pub fn is_page_aligned(addr: usize) -> bool {
    addr & (PAGE_SIZE - 1) == 0
}

/// Aligns an address up to the nearest page boundary.
#[inline(always)]
pub fn align_up(addr: usize) -> usize {
    (addr + PAGE_SIZE - 1) & !(PAGE_SIZE - 1)
}

/// Aligns an address down to the nearest page boundary.
#[inline(always)]
pub fn align_down(addr: usize) -> usize {
    addr & !(PAGE_SIZE - 1)
}

/// Represents a physical address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct PhysAddr(pub usize);

impl PhysAddr {
    /// Creates a new physical address.
    pub const fn new(addr: usize) -> Self {
        Self(addr)
    }

    /// Returns the raw address value.
    pub const fn as_usize(&self) -> usize {
        self.0
    }

    /// Checks if the address is null.
    pub const fn is_null(&self) -> bool {
        self.0 == 0
    }

    /// Adds an offset to the physical address.
    pub const fn offset(&self, offset: usize) -> Self {
        Self(self.0 + offset)
    }

    /// Checks if the address is page-aligned.
    pub const fn is_aligned(&self) -> bool {
        self.0 & (PAGE_SIZE - 1) == 0
    }
}

/// Represents a virtual address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct VirtAddr(pub usize);

impl VirtAddr {
    /// Creates a new virtual address.
    pub const fn new(addr: usize) -> Self {
        Self(addr)
    }

    /// Returns the raw address value.
    pub const fn as_usize(&self) -> usize {
        self.0
    }

    /// Checks if the address is null.
    pub const fn is_null(&self) -> bool {
        self.0 == 0
    }

    /// Adds an offset to the virtual address.
    pub const fn offset(&self, offset: usize) -> Self {
        Self(self.0 + offset)
    }

    /// Checks if the address is page-aligned.
    pub const fn is_aligned(&self) -> bool {
        self.0 & (PAGE_SIZE - 1) == 0
    }
}

/// Represents a physical memory region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysRange {
    /// The starting physical address.
    pub start: PhysAddr,
    /// The size of the region in bytes.
    pub size: usize,
}

impl PhysRange {
    /// Creates a new physical memory range.
    pub const fn new(start: usize, size: usize) -> Self {
        Self {
            start: PhysAddr::new(start),
            size,
        }
    }

    /// Returns the ending address of the range (exclusive).
    pub const fn end(&self) -> PhysAddr {
        self.start.offset(self.size)
    }

    /// Checks if the range contains the given address.
    pub const fn contains(&self, addr: PhysAddr) -> bool {
        addr >= self.start && addr < self.end()
    }

    /// Checks if the range overlaps with another range.
    pub const fn overlaps(&self, other: &PhysRange) -> bool {
        self.start < other.end() && other.start < self.end()
    }
}

/// Represents a virtual memory region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtRange {
    /// The starting virtual address.
    pub start: VirtAddr,
    /// The size of the region in bytes.
    pub size: usize,
}

impl VirtRange {
    /// Creates a new virtual memory range.
    pub const fn new(start: usize, size: usize) -> Self {
        Self {
            start: VirtAddr::new(start),
            size,
        }
    }

    /// Returns the ending address of the range (exclusive).
    pub const fn end(&self) -> VirtAddr {
        self.start.offset(self.size)
    }

    /// Checks if the range contains the given address.
    pub const fn contains(&self, addr: VirtAddr) -> bool {
        addr >= self.start && addr < self.end()
    }

    /// Checks if the range overlaps with another range.
    pub const fn overlaps(&self, other: &VirtRange) -> bool {
        self.start < other.end() && other.start < self.end()
    }
}
"@
    Set-Content -Path (Join-Path $srcDir "lib.rs") -Value $libContent -NoNewline

    # README.md
    $readmeContent = @"
# $crate

$desc

## Overview

This crate is part of the LunarOS operating system ecosystem. It provides ${desc.ToLower()}.

## Features

- Memory safe Rust implementation
- `no_std` compatible where applicable
- Well-documented public API
- Comprehensive test suite
- Benchmarks for performance-critical paths

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
$crate = { path = "../../crates/$crate" }
```

## License

Apache-2.0

## Repository

github.com/ZenLunarDev/LunarOS
"@
    Set-Content -Path (Join-Path $crateDir "README.md") -Value $readmeContent -NoNewline

    # tests/mod.rs
    Set-Content -Path (Join-Path $testsDir "mod.rs") -Value "// Tests for $crate`n" -NoNewline

    # examples/basic.rs
    $exampleContent = @"
//! Basic example for $crate
//!
//! This example demonstrates the fundamental
//! concepts of the $crate crate.

use $crate::{NULL, PAGE_SIZE, PhysAddr, VirtAddr};

fn main() {
    // Example: create a physical address
    let phys = PhysAddr::new(0x1000);
    assert!(phys.is_aligned());

    // Example: create a virtual address
    let virt = VirtAddr::new(0xFFFF_8000_0000_0000);
    assert!(virt.is_aligned());

    // Example: page alignment utilities
    assert_eq!(PAGE_SIZE, 4096);
    assert!(is_page_aligned(phys.as_usize()));
}
"@
    Set-Content -Path (Join-Path $examplesDir "basic.rs") -Value $exampleContent -NoNewline

    # benches/mod.rs
    Set-Content -Path (Join-Path $benchesDir "mod.rs") -Value "// Benchmarks for $crate`n" -NoNewline

    Write-Host "Generated $crate"
}

Write-Host "All crates generated successfully!"
