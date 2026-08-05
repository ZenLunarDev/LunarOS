# LunarOS Crate Overview

## Core Crates

### lunar-boot
UEFI and legacy bootloader for LunarOS. Handles system initialization, memory map parsing, framebuffer setup, and kernel loading.

### lunar-kernel
Core kernel providing scheduler, system calls, interrupt handling, IPC, process management, thread management, and driver framework integration.

### lunar-memory
Virtual and physical memory management including buddy allocator, slab allocator, page cache, and NUMA support.

### lunar-hal
Hardware abstraction layer providing platform-independent interfaces for I/O, interrupts, timers, PCI, and more.

### lunar-arch
Architecture-specific code for x86_64, ARM64, and RISC-V targets.

### lunar-acpi
ACPI table parsing and ACPI driver support for hardware discovery and power management.

### lunar-uefi
UEFI services, protocol implementations, and UEFI runtime support.

### lunar-pci
PCI and PCIe bus enumeration and device driver support.

### lunar-storage
Storage abstraction layer for AHCI, NVMe, and virtio-blk protocols.

### lunar-fs
LunarFS: 64-bit journaling filesystem with copy-on-write support, ACLs, and SSD optimization.

### lunar-device
Device model, device tree, and hotplug support.

### lunar-driver
Modular driver framework and driver loading system.

## Process & Thread Crates

### lunar-process
Process management: creation, termination, address spaces, and process lifecycle.

### lunar-thread
Thread management and thread-local storage support.

### lunar-task
Task scheduler with preemptive multitasking, SMP support, and multiple scheduling policies.

### lunar-ipc
Inter-process communication: message passing, ports, and shared memory.

### lunar-sync
Synchronization primitives: mutex, semaphore, rwlock, and spinlock.

## Graphics Crates

### lunar-graphics
Graphics subsystem: framebuffer management, display modes, and rendering.

### lunar-gpu
GPU abstraction and GPU driver framework.

### lunar-render
2D rendering engine with vector and raster support.

### lunar-compositor
Window compositor with alpha blending, shadows, and blur effects.

### lunar-window
Window management: creation, stacking, focus, and event handling.

## UI Crates

### lunar-ui
UI framework with layout management, event handling, and theming.

### lunar-widget
UI widget toolkit: buttons, labels, text fields, checkboxes, and more.

### lunar-font
Font engine with TrueType/OpenType support and text shaping.

### lunar-input
Input device handling: keyboard, mouse, touchpad, and gamepad.

### lunar-audio
Audio subsystem with PCM, mixer, and device enumeration.

### lunar-network
Network stack: TCP/IP, UDP, DNS, and socket API.

## Desktop Environment Crates

### lunar-shell
Command shell with job control and piping.

### lunar-desktop
Desktop environment: panels, launcher, workspace management.

### lunar-terminal
Terminal emulator with VT100/ANSI support.

## Package & Update Crates

### lunar-package
LunarPkg: package manager with dependency resolution and signing.

### lunar-update
System update mechanism with rollback support.

### lunar-installer
System installer with disk partitioning and formatting.

## Security Crates

### lunar-security
Security subsystem: capabilities, sandboxing, and signing.

### lunar-permission
Capability-based permission system.

### lunar-crypto
Cryptographic primitives: hash, cipher, and RNG.

## Configuration & Service Crates

### lunar-config
Configuration management with TOML/YAML support.

### lunar-settings
System settings and preferences management.

### lunar-registry
System registry for configuration storage.

### lunar-service
Service manager for system and user services.

### lunar-session
User session management and session daemon.

### lunar-login
Login manager with authentication and greeter.

## Power & Monitor Crates

### lunar-power
Power management: sleep, hibernate, battery monitoring.

### lunar-monitor
Display monitor detection and EDID parsing.

## File Management Crates

### lunar-files
File management utilities and file operations.

### lunar-explorer
File explorer with tree view and search.

## Caching & Utilities

### lunar-cache
Caching subsystem with LRU and TTL eviction.

### lunar-time
Time and clock management with RTC and timers.

### lunar-utils
Utility functions and common helpers.

## Debug & Testing Crates

### lunar-debug
Debugging utilities: printf, serial log, debug console.

### lunar-profiler
Performance profiler with CPU and memory tracking.

### lunar-logger
Kernel and system logging with ring buffer.

### lunar-testing
Testing framework for kernel and userspace.

### lunar-cli
Command-line interface toolkit and parser.

## SDK Crates

### lunar-sdk
Application SDK with native APIs and tooling.

### lunar-api
Public API definitions and FFI bindings.

### lunar-app
Application framework and lifecycle management.

### lunar-runtime
Runtime support: initialization, shutdown, core services.

## Theme & Animation Crates

### lunar-theme
Theme engine with dark/light mode and custom themes.

### lunar-animation
Animation engine with easing functions and timeline.

### lunar-icon
Icon engine with SVG/PNG support and icon themes.

### lunar-image
Image decoding and rendering for common formats.