//! PCI bus enumeration and device discovery
//!
//! This module provides functionality to scan the PCI bus and identify
//! network devices (e1000, virtio-net, etc.)

use alloc::format;
use alloc::vec::Vec;
use core::fmt;

/// PCI Configuration Space Address
const PCI_CONFIG_ADDRESS: u16 = 0xCF8;
/// PCI Configuration Space Data
const PCI_CONFIG_DATA: u16 = 0xCFC;

/// PCI Device Class Codes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PciClassCode {
    NetworkController = 0x02,
    StorageController = 0x01,
    DisplayController = 0x03,
    BridgeDevice = 0x06,
    Unknown = 0xFF,
}

impl From<u8> for PciClassCode {
    fn from(value: u8) -> Self {
        match value {
            0x01 => PciClassCode::StorageController,
            0x02 => PciClassCode::NetworkController,
            0x03 => PciClassCode::DisplayController,
            0x06 => PciClassCode::BridgeDevice,
            _ => PciClassCode::Unknown,
        }
    }
}

/// PCI Network Device Subclass Codes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PciNetworkSubclass {
    EthernetController = 0x00,
    TokenRingController = 0x01,
    FddiController = 0x02,
    AtmController = 0x03,
    IsdnController = 0x04,
    WorldFipController = 0x05,
    PicmgController = 0x06,
    InfinibandController = 0x07,
    FabricController = 0x08,
    Unknown = 0xFF,
}

impl From<u8> for PciNetworkSubclass {
    fn from(value: u8) -> Self {
        match value {
            0x00 => PciNetworkSubclass::EthernetController,
            0x01 => PciNetworkSubclass::TokenRingController,
            0x02 => PciNetworkSubclass::FddiController,
            0x03 => PciNetworkSubclass::AtmController,
            0x04 => PciNetworkSubclass::IsdnController,
            0x05 => PciNetworkSubclass::WorldFipController,
            0x06 => PciNetworkSubclass::PicmgController,
            0x07 => PciNetworkSubclass::InfinibandController,
            0x08 => PciNetworkSubclass::FabricController,
            _ => PciNetworkSubclass::Unknown,
        }
    }
}

/// PCI Device Vendor IDs
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PciVendorId {
    Intel = 0x8086,
    RedHatVirtio = 0x1AF4,
    Unknown = 0xFFFF,
}

impl From<u16> for PciVendorId {
    fn from(value: u16) -> Self {
        match value {
            0x8086 => PciVendorId::Intel,
            0x1AF4 => PciVendorId::RedHatVirtio,
            _ => PciVendorId::Unknown,
        }
    }
}

/// PCI Device IDs for Network Controllers
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PciDeviceId {
    // Intel e1000 series
    E1000 = 0x100E,
    E1000E = 0x10D3,

    // Virtio devices
    VirtioNet = 0x1000,

    Unknown = 0xFFFF,
}

impl From<u16> for PciDeviceId {
    fn from(value: u16) -> Self {
        match value {
            0x100E => PciDeviceId::E1000,
            0x10D3 => PciDeviceId::E1000E,
            0x1000 => PciDeviceId::VirtioNet,
            _ => PciDeviceId::Unknown,
        }
    }
}

/// PCI Device Structure
#[derive(Debug, Clone)]
pub struct PciDevice {
    pub bus: u8,
    pub device: u8,
    pub function: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class_code: u8,
    pub subclass: u8,
    pub prog_if: u8,
    pub revision_id: u8,
    pub header_type: u8,
    pub bars: [u32; 6],
}

impl PciDevice {
    /// Create a new PCI device from raw configuration space
    pub fn new(bus: u8, device: u8, function: u8) -> Option<Self> {
        let vendor_id = read_config_word(bus, device, function, 0x00);
        if vendor_id == 0xFFFF {
            return None;
        }

        let device_id = read_config_word(bus, device, function, 0x02);
        let class_rev = read_config_dword(bus, device, function, 0x08);

        Some(PciDevice {
            bus,
            device,
            function,
            vendor_id,
            device_id,
            class_code: ((class_rev >> 24) & 0xFF) as u8,
            subclass: ((class_rev >> 16) & 0xFF) as u8,
            prog_if: ((class_rev >> 8) & 0xFF) as u8,
            revision_id: (class_rev & 0xFF) as u8,
            header_type: ((read_config_dword(bus, device, function, 0x0C) >> 16) & 0xFF) as u8,
            bars: [
                read_config_dword(bus, device, function, 0x10),
                read_config_dword(bus, device, function, 0x14),
                read_config_dword(bus, device, function, 0x18),
                read_config_dword(bus, device, function, 0x1C),
                read_config_dword(bus, device, function, 0x20),
                read_config_dword(bus, device, function, 0x24),
            ],
        })
    }

    /// Check if this device is a network controller
    pub fn is_network_controller(&self) -> bool {
        self.class_code == PciClassCode::NetworkController as u8
    }

    /// Check if this is an Intel e1000 device
    pub fn is_e1000(&self) -> bool {
        self.vendor_id == PciVendorId::Intel as u16
            && (self.device_id == PciDeviceId::E1000 as u16
                || self.device_id == PciDeviceId::E1000E as u16)
    }

    /// Check if this is a virtio-net device
    pub fn is_virtio_net(&self) -> bool {
        self.vendor_id == PciVendorId::RedHatVirtio as u16
            && self.device_id == PciDeviceId::VirtioNet as u16
    }

    /// Get the device name as a string
    pub fn device_name(&self) -> &'static str {
        match PciVendorId::from(self.vendor_id) {
            PciVendorId::Intel => match PciDeviceId::from(self.device_id) {
                PciDeviceId::E1000 => "Intel e1000 Ethernet Controller",
                PciDeviceId::E1000E => "Intel e1000e Ethernet Controller",
                _ => "Intel Unknown Device",
            },
            PciVendorId::RedHatVirtio => match PciDeviceId::from(self.device_id) {
                PciDeviceId::VirtioNet => "Virtio Network Device",
                _ => "Virtio Unknown Device",
            },
            _ => "Unknown Device",
        }
    }
}

impl fmt::Display for PciDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "PCI {:02X}:{:02X}.{:X} {:04X}:{:04X} {}",
            self.bus,
            self.device,
            self.function,
            self.vendor_id,
            self.device_id,
            self.device_name()
        )
    }
}

/// Read a 32-bit value from PCI configuration space
fn read_config_dword(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    let address: u32 = 0x80000000
        | ((bus as u32) << 16)
        | ((device as u32) << 11)
        | ((function as u32) << 8)
        | ((offset as u32) & 0xFC);

    unsafe {
        // Write address to PCI_CONFIG_ADDRESS
        core::arch::asm!(
            "out dx, eax",
            in("dx") PCI_CONFIG_ADDRESS,
            in("eax") address,
            options(nostack, nomem)
        );

        // Read data from PCI_CONFIG_DATA
        let mut result: u32;
        core::arch::asm!(
            "in eax, dx",
            out("eax") result,
            in("dx") PCI_CONFIG_DATA,
            options(nostack, nomem)
        );

        result
    }
}

/// Read a 16-bit value from PCI configuration space
fn read_config_word(bus: u8, device: u8, function: u8, offset: u8) -> u16 {
    let dword = read_config_dword(bus, device, function, offset & 0xFC);
    let shift = (offset & 0x02) * 8;
    ((dword >> shift) & 0xFFFF) as u16
}

/// Initialize PCI bus enumeration
pub fn init() -> Result<(), &'static str> {
    crate::arch::console::write_line("Initializing PCI bus...");

    // Test PCI access by reading vendor ID of first device
    let vendor_id = read_config_word(0, 0, 0, 0x00);
    if vendor_id == 0xFFFF {
        return Err("PCI bus not accessible");
    }

    Ok(())
}

/// Scan PCI bus for all devices
pub fn scan_bus() -> Vec<PciDevice> {
    let mut devices = Vec::new();

    // Scan all possible buses (0-255)
    for bus in 0..=255 {
        // Scan all devices on this bus (0-31)
        for device in 0..32 {
            // Check function 0 first
            if let Some(dev) = PciDevice::new(bus as u8, device as u8, 0) {
                devices.push(dev.clone());

                // Check if this is a multi-function device
                let header_type = dev.header_type;
                if (header_type & 0x80) != 0 {
                    // Multi-function device, scan additional functions
                    for function in 1..8 {
                        if let Some(dev) = PciDevice::new(bus as u8, device as u8, function) {
                            devices.push(dev);
                        }
                    }
                }
            }
        }
    }

    devices
}

/// Find all network devices on PCI bus
pub fn find_network_devices() -> Vec<PciDevice> {
    let all_devices = scan_bus();
    crate::arch::console::write_line(&format!("Scanned {} total PCI devices", all_devices.len()));

    let network_devices: Vec<PciDevice> = all_devices
        .into_iter()
        .filter(|dev| dev.is_network_controller())
        .collect();

    crate::arch::console::write_line(&format!("Found {} network devices", network_devices.len()));

    for dev in &network_devices {
        crate::arch::console::write_line(&format!("  Network device: {}", dev));
    }

    network_devices
}

/// Print all PCI devices (for debugging)
pub fn print_all_devices() {
    let devices = scan_bus();
    crate::arch::console::write_line(&format!("Found {} PCI device(s)", devices.len()));

    for device in devices {
        crate::arch::console::write_line(&format!("  {}", device));
    }
}
