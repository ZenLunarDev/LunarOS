//! PCI and PCIe bus enumeration and device drivers for LunarOS.
//!
//! This crate provides PCI (Peripheral Component Interconnect) and
//! PCIe (PCI Express) support for LunarOS. It handles bus enumeration,
//! device discovery, and configuration space access.
//!
//! # Design
//!
//! PCI devices are discovered by scanning the PCI configuration space
//! using the CONFIG_ADDRESS and CONFIG_DATA I/O ports (on x86) or
//! the MMCONFIG mechanism (for PCIe). Each device is identified by
//! its bus, device, and function (BDF) address.

#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use lunar_hal::{PortAddress, read_port_u32, write_port_u32};

/// PCI device identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct PciDeviceId(pub u16);

impl PciDeviceId {
    /// Creates a new PCI device ID.
    pub const fn new(id: u16) -> Self {
        Self(id)
    }

    /// Returns the raw device ID.
    pub const fn as_u16(&self) -> u16 {
        self.0
    }
}

/// PCI vendor identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct PciVendorId(pub u16);

impl PciVendorId {
    /// Creates a new PCI vendor ID.
    pub const fn new(id: u16) -> Self {
        Self(id)
    }

    /// Returns the raw vendor ID.
    pub const fn as_u16(&self) -> u16 {
        self.0
    }
}

/// PCI BDF (Bus-Device-Function) address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct PciBdf(pub u32);

impl PciBdf {
    /// Creates a new BDF address from bus, device, and function.
    pub const fn new(bus: u8, device: u8, function: u8) -> Self {
        Self(((bus as u32) << 16) | ((device as u32) << 11) | ((function as u32) << 8))
    }

    /// Returns the bus number.
    pub const fn bus(&self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    /// Returns the device number.
    pub const fn device(&self) -> u8 {
        ((self.0 >> 11) & 0x1F) as u8
    }

    /// Returns the function number.
    pub const fn function(&self) -> u8 {
        ((self.0 >> 8) & 0x7) as u8
    }
}

/// PCI configuration space header.
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct PciHeader {
    /// Vendor ID.
    pub vendor_id: u16,
    /// Device ID.
    pub device_id: u16,
    /// Command register.
    pub command: u16,
    /// Status register.
    pub status: u16,
    /// Revision ID.
    pub revision_id: u8,
    /// Programming interface.
    pub prog_if: u8,
    /// Subclass.
    pub subclass: u8,
    /// Class code.
    pub class_code: u8,
    /// Cache line size.
    pub cache_line_size: u8,
    /// Latency timer.
    pub latency_timer: u8,
    /// Header type.
    pub header_type: u8,
    /// BIST (Built-in Self Test).
    pub bist: u8,
}

impl PciHeader {
    /// Creates a new PCI header.
    pub const fn new() -> Self {
        Self {
            vendor_id: 0,
            device_id: 0,
            command: 0,
            status: 0,
            revision_id: 0,
            prog_if: 0,
            subclass: 0,
            class_code: 0,
            cache_line_size: 0,
            latency_timer: 0,
            header_type: 0,
            bist: 0,
        }
    }
}

/// PCI device information.
#[derive(Debug, Clone, Copy)]
pub struct PciDevice {
    /// The BDF address.
    pub bdf: PciBdf,
    /// The PCI header.
    pub header: PciHeader,
    /// The BAR0 address.
    pub bar0: u32,
    /// The BAR1 address.
    pub bar1: u32,
    /// The interrupt line.
    pub interrupt_line: u8,
    /// The interrupt pin.
    pub interrupt_pin: u8,
}

impl PciDevice {
    /// Creates a new PCI device.
    pub const fn new(bdf: PciBdf) -> Self {
        Self {
            bdf,
            header: PciHeader::new(),
            bar0: 0,
            bar1: 0,
            interrupt_line: 0,
            interrupt_pin: 0,
        }
    }
}

/// PCI class codes.
pub mod class {
    /// Unclassified device.
    pub const UNCLASSIFIED: u8 = 0x00;
    /// Mass storage controller.
    pub const MASS_STORAGE: u8 = 0x01;
    /// Network controller.
    pub const NETWORK: u8 = 0x02;
    /// Display controller.
    pub const DISPLAY: u8 = 0x03;
    /// Multimedia controller.
    pub const MULTIMEDIA: u8 = 0x04;
    /// Memory controller.
    pub const MEMORY: u8 = 0x05;
    /// Bridge device.
    pub const BRIDGE: u8 = 0x06;
    /// Simple communication controller.
    pub const COMMUNICATION: u8 = 0x07;
    /// Base system peripheral.
    pub const BASE_SYSTEM: u8 = 0x08;
    /// Input device.
    pub const INPUT: u8 = 0x09;
    /// Docking station.
    pub const DOCKING: u8 = 0x0A;
    /// Processor.
    pub const PROCESSOR: u8 = 0x0B;
    /// Serial bus controller.
    pub const SERIAL_BUS: u8 = 0x0C;
    /// Wireless controller.
    pub const WIRELESS: u8 = 0x0D;
    /// Intelligent controller.
    pub const INTELLIGENT: u8 = 0x0E;
    /// Satellite communication controller.
    pub const SATELLITE: u8 = 0x0F;
    /// Encryption controller.
    pub const ENCRYPTION: u8 = 0x10;
    /// Signal processing controller.
    pub const SIGNAL_PROCESSING: u8 = 0x11;
    /// Processing accelerators.
    pub const ACCELERATOR: u8 = 0x12;
    /// Non-essential instrumentation.
    pub const NON_ESSENTIAL: u8 = 0x13;
    /// Reserved.
    pub const RESERVED: u8 = 0xFF;
}

/// PCI vendor IDs.
pub mod vendor {
    /// Intel.
    pub const INTEL: u16 = 0x8086;
    /// AMD.
    pub const AMD: u16 = 0x1022;
    /// NVIDIA.
    pub const NVIDIA: u16 = 0x10DE;
    /// Broadcom.
    pub const BROADCOM: u16 = 0x14E4;
    /// Realtek.
    pub const REALTEK: u16 = 0x10EC;
    /// QEMU.
    pub const QEMU: u16 = 0x1AF4;
}

/// PCI configuration address port.
const CONFIG_ADDRESS: u16 = 0xCF8;
/// PCI configuration data port.
const CONFIG_DATA: u16 = 0xCFC;

/// Creates a PCI configuration address.
const fn pci_config_address(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    (1u32 << 31)
        | ((bus as u32) << 16)
        | ((device as u32) << 11)
        | ((function as u32) << 8)
        | ((offset as u32) & 0xFC)
}

/// Reads a 32-bit value from PCI configuration space.
pub unsafe fn read_config_dword(bdf: PciBdf, offset: u8) -> u32 {
    let address = pci_config_address(bdf.bus(), bdf.device(), bdf.function(), offset);
    unsafe {
        write_port_u32(PortAddress::new(CONFIG_ADDRESS), address);
        read_port_u32(PortAddress::new(CONFIG_DATA))
    }
}

/// Writes a 32-bit value to PCI configuration space.
pub unsafe fn write_config_dword(bdf: PciBdf, offset: u8, value: u32) {
    let address = pci_config_address(bdf.bus(), bdf.device(), bdf.function(), offset);
    unsafe {
        write_port_u32(PortAddress::new(CONFIG_ADDRESS), address);
        write_port_u32(PortAddress::new(CONFIG_DATA), value);
    }
}

/// Reads a 16-bit value from PCI configuration space.
pub unsafe fn read_config_word(bdf: PciBdf, offset: u8) -> u16 {
    let dword = read_config_dword(bdf, offset);
    ((dword >> ((offset & 2) * 8)) & 0xFFFF) as u16
}

/// Reads an 8-bit value from PCI configuration space.
pub unsafe fn read_config_byte(bdf: PciBdf, offset: u8) -> u8 {
    let dword = read_config_dword(bdf, offset);
    ((dword >> ((offset & 3) * 8)) & 0xFF) as u8
}

/// Enumerates all PCI devices on the system.
pub fn enumerate_devices() -> Vec<PciDevice> {
    let mut devices = Vec::new();

    for bus in 0..=255u8 {
        for device in 0..32u8 {
            for function in 0..8u8 {
                let bdf = PciBdf::new(bus, device, function);
                let vendor_id = unsafe { read_config_word(bdf, 0x00) };

                if vendor_id != 0xFFFF && vendor_id != 0 {
                    let mut pci_device = PciDevice::new(bdf);

                    unsafe {
                        pci_device.header.vendor_id = vendor_id;
                        pci_device.header.device_id = read_config_word(bdf, 0x02);
                        pci_device.header.command = read_config_word(bdf, 0x04);
                        pci_device.header.status = read_config_word(bdf, 0x06);
                        pci_device.header.revision_id = read_config_byte(bdf, 0x08);
                        pci_device.header.prog_if = read_config_byte(bdf, 0x09);
                        pci_device.header.subclass = read_config_byte(bdf, 0x0A);
                        pci_device.header.class_code = read_config_byte(bdf, 0x0B);
                        pci_device.header.cache_line_size = read_config_byte(bdf, 0x0C);
                        pci_device.header.latency_timer = read_config_byte(bdf, 0x0D);
                        pci_device.header.header_type = read_config_byte(bdf, 0x0E);
                        pci_device.header.bist = read_config_byte(bdf, 0x0F);

                        pci_device.bar0 = read_config_dword(bdf, 0x10);
                        pci_device.bar1 = read_config_dword(bdf, 0x14);
                        pci_device.interrupt_line = read_config_byte(bdf, 0x3C);
                        pci_device.interrupt_pin = read_config_byte(bdf, 0x3D);
                    }

                    let vendor_id = pci_device.header.vendor_id;
                    let device_id = pci_device.header.device_id;
                    let class_code = pci_device.header.class_code;
                    let subclass = pci_device.header.subclass;
                    let prog_if = pci_device.header.prog_if;

                    log::info!(
                        "PCI: {:02x}:{:02x}.{} vendor={:04x} device={:04x} class={:02x}:{:02x}:{:02x}",
                        bus,
                        device,
                        function,
                        vendor_id,
                        device_id,
                        class_code,
                        subclass,
                        prog_if
                    );

                    devices.push(pci_device);

                    // If this is not a multi-function device, skip remaining functions
                    if unsafe { read_config_byte(bdf, 0x0E) } & 0x80 == 0 {
                        break;
                    }
                }
            }
        }
    }

    devices
}

/// Initializes the PCI subsystem.
pub fn init() {
    log::info!("PCI subsystem initialized");
    let devices = enumerate_devices();
    log::info!("Found {} PCI devices", devices.len());
}
