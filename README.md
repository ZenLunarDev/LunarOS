# LunarOS

A modern, minimalist desktop operating system built in Rust.

Inspired by the usability of Windows 11 but significantly lighter, faster, cleaner, and easier to maintain.

## Design Philosophy

- **Performance First** — Sub-5-second boot, 150-350MB idle RAM
- **Security by Default** — Capability-based permissions, ASLR, DEP, signed packages
- **Zero-cost Abstractions** — No runtime overhead for safe abstractions
- **Memory Safety** — Rust guarantees at every layer
- **Minimal Resource Usage** — No unnecessary background services
- **Modular Components** — Every subsystem is replaceable
- **Contributor Friendly** — Clear APIs, extensive docs, semantic versioning

## Architecture

```
lunar-boot     → Bootloader (UEFI + Legacy)
lunar-kernel   → Core kernel (scheduler, syscall, IPC)
lunar-memory   → Virtual/physical memory management
lunar-hal      → Hardware abstraction layer
lunar-arch     → Architecture-specific code (x86_64, ARM64)
lunar-acpi     → ACPI parsing and management
lunar-uefi     → UEFI services and protocol support
lunar-pci      → PCI/PCIe bus enumeration and drivers
lunar-storage  → Storage abstraction (AHCI, NVMe)
lunar-fs       → LunarFS filesystem (64-bit, journaling)
lunar-device   → Device model and hotplug
lunar-driver   → Driver framework and module system
lunar-process  → Process management
lunar-thread   → Thread management
lunar-task     → Task scheduler
lunar-ipc      → Inter-process communication
lunar-sync     → Synchronization primitives
lunar-graphics → Graphics subsystem
lunar-gpu      → GPU abstraction and drivers
lunar-render   → 2D rendering engine
lunar-compositor → Window compositor
lunar-window   → Window management
lunar-ui       → UI framework
lunar-widget   → UI widget toolkit
lunar-font     → Font rendering engine
lunar-input    → Input device handling
lunar-audio    → Audio subsystem
lunar-network  → Network stack
lunar-shell    → Shell implementation
lunar-desktop  → Desktop environment
lunar-terminal → Terminal emulator
lunar-package  → Package manager (LunarPkg)
lunar-update   → System update mechanism
lunar-service  → Service manager
lunar-config   → Configuration management
lunar-security → Security subsystem
lunar-permission → Capability-based permissions
lunar-installer → System installer
lunar-debug    → Debugging utilities
lunar-profiler → Performance profiler
lunar-logger   → Kernel and system logging
lunar-testing  → Testing framework
lunar-cli      → Command-line interface toolkit
lunar-sdk      → Application SDK
lunar-api      → Public API definitions
lunar-app      → Application framework
lunar-runtime  → Runtime support
lunar-theme    → Theme and styling engine
lunar-animation → Animation engine
lunar-icon     → Icon engine
lunar-image    → Image decoding and rendering
lunar-settings → System settings
lunar-power    → Power management
lunar-monitor  → Display monitor management
lunar-session  → User session management
lunar-login    → Login manager
lunar-files    → File management utilities
lunar-explorer → File explorer
lunar-registry → System registry
lunar-cache    → Caching subsystem
lunar-crypto   → Cryptographic primitives
lunar-time     → Time and clock management
lunar-utils    → Utility functions and helpers
```

## Quick Start

```bash
# Clone the repository
git clone https://github.com/ZenLunarDev/LunarOS.git
cd LunarOS

# Build the kernel
cargo build -p lunar-kernel

# Run in QEMU
cargo run -p lunar-kernel --target x86_64-unknown-none
```

## Requirements

- Rust 1.97+ (latest stable)
- QEMU (for testing)
- Git

## License

Apache-2.0

## Repository

github.com/ZenLunarDev/LunarOS
