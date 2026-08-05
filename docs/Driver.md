# LunarOS Driver Framework

## Overview

The driver framework provides a modular system for loading, managing, and unloading device drivers. Drivers are loaded as kernel modules and register themselves with the device framework for specific device types.

## Driver Architecture

### Driver Registration

Drivers register themselves with the device framework by providing:
- Driver name
- Supported device types
- Driver version
- Probe and attach functions

### Device Enumeration

The device framework enumerates devices on the system and matches them with appropriate drivers. This includes:
- PCI device enumeration
- USB device enumeration
- Hotplug event handling

### Driver Lifecycle

1. **Loading** — Driver module is loaded into the kernel
2. **Probing** — Driver probes for supported devices
3. **Attaching** — Driver attaches to matched devices
4. **Running** — Driver handles device operations
5. **Detaching** — Driver detaches from devices
6. **Unloading** — Driver module is removed from the kernel

## Supported Buses

### PCI/PCIe

PCI device drivers use the PCI configuration space for device discovery and communication.

**Features:**
- Bus enumeration
- Device discovery
- Configuration space access
- MSI/MSI-X interrupt support

### USB

USB device drivers handle USB device enumeration and communication.

**Features:**
- Device enumeration
- Endpoint management
- Transfer scheduling
- Hotplug support

### AHCI

AHCI drivers provide SATA storage access.

**Features:**
- Native Command Queuing (NCQ)
- Hotplug support
- Power management

### NVMe

NVMe drivers provide SSD storage access.

**Features:**
- Command queues
- Namespace management
- Power management

### VirtIO

VirtIO drivers provide paravirtualized device access for virtual machines.

**Features:**
- Device discovery
- Ring buffer communication
- Feature negotiation

### Framebuffer

Framebuffer drivers provide display output support.

**Features:**
- Mode setting
- Framebuffer access
- Console output

### GPU

GPU drivers provide graphics acceleration.

**Features:**
- Device discovery
- Command submission
- Memory management
- Display output

## Driver API

```rust
pub trait Driver {
    fn name(&self) -> &'static str;
    fn probe(&self, device: &Device) -> bool;
    fn attach(&mut self, device: &Device) -> Result<(), ()>;
    fn detach(&mut self, device: &Device) -> Result<(), ()>;
    fn suspend(&mut self) -> Result<(), ()>;
    fn resume(&mut self) -> Result<(), ()>;
}
```

## Module System

Drivers are loaded as modules into the kernel. The module system provides:
- Dynamic loading and unloading
- Symbol resolution
- Dependency management
- Version checking