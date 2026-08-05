# LunarOS Architecture

## Overview

LunarOS is a modern, minimalist desktop operating system built entirely in Rust. It is designed to be lightweight, secure, and modular, with a target idle RAM usage of 150-350MB and a boot time of under 5 seconds on SSD.

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                    User Applications                        │
├─────────────────────────────────────────────────────────────┤
│  lunar-sdk │ lunar-app │ lunar-cli │ lunar-shell │ lunar-desktop │
├─────────────────────────────────────────────────────────────┤
│  Window Manager │ Compositor │ Renderer │ UI Framework     │
├─────────────────────────────────────────────────────────────┤
│  Display Server │ Graphics │ GPU Drivers │ Framebuffer     │
├─────────────────────────────────────────────────────────────┤
│  File System │ Storage │ Device Framework │ Driver Layer    │
├─────────────────────────────────────────────────────────────┤
│  Scheduler │ IPC │ Process │ Thread │ Memory Manager       │
├─────────────────────────────────────────────────────────────┤
│  Kernel │ Interrupt │ System Calls │ Security │ HAL        │
├─────────────────────────────────────────────────────────────┤
│  Bootloader │ Firmware │ Hardware                            │
└─────────────────────────────────────────────────────────────┘
```

## Design Principles

1. **Performance First** — Sub-5-second boot, 150-350MB idle RAM
2. **Security by Default** — Capability-based permissions, ASLR, DEP, signed packages
3. **Zero-cost Abstractions** — No runtime overhead for safe abstractions
4. **Memory Safety** — Rust guarantees at every layer
5. **Minimal Resource Usage** — No unnecessary background services
6. **Modular Components** — Every subsystem is replaceable
7. **Contributor Friendly** — Clear APIs, extensive docs, semantic versioning

## Crate Organization

The LunarOS ecosystem is organized into 60+ crates, each with a single responsibility:

| Category | Crates |
|----------|--------|
| **Boot** | lunar-boot |
| **Kernel** | lunar-kernel |
| **Memory** | lunar-memory |
| **Hardware** | lunar-hal, lunar-arch, lunar-acpi, lunar-uefi |
| **Device** | lunar-pci, lunar-storage, lunar-device, lunar-driver |
| **File System** | lunar-fs |
| **Process** | lunar-process, lunar-thread, lunar-task |
| **IPC** | lunar-ipc, lunar-sync |
| **Graphics** | lunar-graphics, lunar-gpu, lunar-render, lunar-compositor |
| **Window** | lunar-window |
| **UI** | lunar-ui, lunar-widget, lunar-font |
| **Input** | lunar-input |
| **Audio** | lunar-audio |
| **Network** | lunar-network |
| **Desktop** | lunar-desktop, lunar-shell, lunar-terminal |
| **Package** | lunar-package, lunar-update, lunar-installer |
| **Security** | lunar-security, lunar-permission, lunar-crypto |
| **Config** | lunar-config, lunar-settings, lunar-registry |
| **Service** | lunar-service, lunar-session, lunar-login |
| **Power** | lunar-power, lunar-monitor |
| **Files** | lunar-files, lunar-explorer |
| **Cache** | lunar-cache |
| **Time** | lunar-time |
| **Utils** | lunar-utils |
| **Debug** | lunar-debug, lunar-profiler, lunar-logger |
| **Testing** | lunar-testing |
| **CLI** | lunar-cli |
| **SDK** | lunar-sdk, lunar-api, lunar-app, lunar-runtime |
| **Theme** | lunar-theme, lunar-animation, lunar-icon, lunar-image |

## Target Architectures

- x86_64 (primary)
- ARM64 (secondary)
- RISC-V (future)

## Performance Goals

| Metric | Target |
|--------|--------|
| Boot time | < 5 seconds (SSD) |
| Idle RAM | 150-350 MB |
| Idle CPU | Near zero |
| Animation | 60 FPS minimum |
| App launch | Fast |
| Input latency | Low |