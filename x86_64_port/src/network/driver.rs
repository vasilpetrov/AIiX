//! Network device driver abstraction
//!
//! This module provides a trait-based interface for network device drivers
//! and implementations for specific hardware (e1000, virtio-net).

use alloc::collections::VecDeque;
use alloc::vec;
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::time::Instant;

use super::pci::PciDevice;

/// Network device driver trait
pub trait NetworkDriver: Device {
    /// Get the driver name
    fn name(&self) -> &'static str;

    /// Get the MAC address
    fn mac_address(&self) -> [u8; 6];

    /// Check if the device is ready to transmit
    fn can_transmit(&self) -> bool;

    /// Check if the device has packets to receive
    fn can_receive(&self) -> bool;

    /// Get device statistics
    fn stats(&self) -> DeviceStats;

    /// Reset the device
    fn reset(&mut self);
}

/// Device statistics
#[derive(Debug, Clone, Default)]
pub struct DeviceStats {
    pub tx_packets: u64,
    pub tx_bytes: u64,
    pub tx_errors: u64,
    pub rx_packets: u64,
    pub rx_bytes: u64,
    pub rx_errors: u64,
}

/// Network driver type
pub enum DriverType {
    E1000(E1000Driver),
    VirtioNet(VirtioNetDriver),
    Loopback(LoopbackDriver),
    Unknown,
}

impl NetworkDriver for DriverType {
    fn name(&self) -> &'static str {
        match self {
            DriverType::E1000(driver) => driver.name(),
            DriverType::VirtioNet(driver) => driver.name(),
            DriverType::Loopback(driver) => driver.name(),
            DriverType::Unknown => "Unknown Driver",
        }
    }

    fn mac_address(&self) -> [u8; 6] {
        match self {
            DriverType::E1000(driver) => driver.mac_address(),
            DriverType::VirtioNet(driver) => driver.mac_address(),
            DriverType::Loopback(driver) => driver.mac_address(),
            DriverType::Unknown => [0; 6],
        }
    }

    fn can_transmit(&self) -> bool {
        match self {
            DriverType::E1000(driver) => driver.can_transmit(),
            DriverType::VirtioNet(driver) => driver.can_transmit(),
            DriverType::Loopback(driver) => driver.can_transmit(),
            DriverType::Unknown => false,
        }
    }

    fn can_receive(&self) -> bool {
        match self {
            DriverType::E1000(driver) => driver.can_receive(),
            DriverType::VirtioNet(driver) => driver.can_receive(),
            DriverType::Loopback(driver) => driver.can_receive(),
            DriverType::Unknown => false,
        }
    }

    fn stats(&self) -> DeviceStats {
        match self {
            DriverType::E1000(driver) => driver.stats(),
            DriverType::VirtioNet(driver) => driver.stats(),
            DriverType::Loopback(driver) => driver.stats(),
            DriverType::Unknown => DeviceStats::default(),
        }
    }

    fn reset(&mut self) {
        match self {
            DriverType::E1000(driver) => driver.reset(),
            DriverType::VirtioNet(driver) => driver.reset(),
            DriverType::Loopback(driver) => driver.reset(),
            DriverType::Unknown => (),
        }
    }
}

impl Device for DriverType {
    type RxToken<'a>
        = UnifiedRxToken
    where
        Self: 'a;
    type TxToken<'a>
        = UnifiedTxToken<'a>
    where
        Self: 'a;

    fn receive(&mut self, timestamp: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        match self {
            DriverType::E1000(driver) => driver
                .receive(timestamp)
                .map(|(rx, tx)| (UnifiedRxToken::Driver(rx), UnifiedTxToken::Driver(tx))),
            DriverType::VirtioNet(driver) => driver
                .receive(timestamp)
                .map(|(rx, tx)| (UnifiedRxToken::Driver(rx), UnifiedTxToken::Driver(tx))),
            DriverType::Loopback(driver) => driver
                .receive(timestamp)
                .map(|(rx, tx)| (UnifiedRxToken::Loopback(rx), UnifiedTxToken::Loopback(tx))),
            DriverType::Unknown => None,
        }
    }

    fn transmit(&mut self, timestamp: Instant) -> Option<Self::TxToken<'_>> {
        match self {
            DriverType::E1000(driver) => driver.transmit(timestamp).map(UnifiedTxToken::Driver),
            DriverType::VirtioNet(driver) => driver.transmit(timestamp).map(UnifiedTxToken::Driver),
            DriverType::Loopback(driver) => {
                driver.transmit(timestamp).map(UnifiedTxToken::Loopback)
            }
            DriverType::Unknown => None,
        }
    }

    fn capabilities(&self) -> DeviceCapabilities {
        match self {
            DriverType::E1000(driver) => driver.capabilities(),
            DriverType::VirtioNet(driver) => driver.capabilities(),
            DriverType::Loopback(driver) => driver.capabilities(),
            DriverType::Unknown => DeviceCapabilities::default(),
        }
    }
}

/// Unified RxToken enum for all driver types
pub enum UnifiedRxToken {
    Driver(DriverRxToken),
    Loopback(LoopbackRxToken),
}

impl RxToken for UnifiedRxToken {
    fn consume<R, F>(self, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        match self {
            UnifiedRxToken::Driver(token) => token.consume(f),
            UnifiedRxToken::Loopback(token) => token.consume(f),
        }
    }
}

/// Unified TxToken enum for all driver types
pub enum UnifiedTxToken<'a> {
    Driver(DriverTxToken),
    Loopback(LoopbackTxToken<'a>),
}

impl<'a> TxToken for UnifiedTxToken<'a> {
    fn consume<R, F>(self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        match self {
            UnifiedTxToken::Driver(token) => token.consume(len, f),
            UnifiedTxToken::Loopback(token) => token.consume(len, f),
        }
    }
}

/// Driver RxToken wrapper
pub struct DriverRxToken {
    buffer: [u8; 1514],
    len: usize,
}

impl RxToken for DriverRxToken {
    fn consume<R, F>(self, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        let mut buffer = self.buffer;
        f(&mut buffer[..self.len])
    }
}

/// Driver TxToken wrapper
pub struct DriverTxToken {
    buffer: [u8; 1514],
}

impl TxToken for DriverTxToken {
    fn consume<R, F>(self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        let mut buffer = self.buffer;
        f(&mut buffer[..len])
    }
}

/// Intel e1000 Network Driver
pub struct E1000Driver {
    pci_device: PciDevice,
    mac_address: [u8; 6],
    stats: DeviceStats,
    io_base: u32,
    mem_base: u32,
}

impl E1000Driver {
    /// Create a new e1000 driver from PCI device
    pub fn new(pci_device: PciDevice) -> Result<Self, &'static str> {
        if !pci_device.is_e1000() {
            return Err("Not an e1000 device");
        }

        // Extract BAR0 (I/O or Memory mapped)
        let bar0 = pci_device.bars[0];
        let io_base = if (bar0 & 0x01) != 0 {
            // I/O space
            bar0 & !0x03
        } else {
            // Memory space
            bar0 & !0x0F
        };

        // Extract BAR1 (Memory mapped)
        let bar1 = pci_device.bars[1];
        let mem_base = bar1 & !0x0F;

        // TODO: Read MAC address from device registers

        Ok(E1000Driver {
            pci_device,
            mac_address: [0x52, 0x54, 0x00, 0x12, 0x34, 0x56], // Default QEMU MAC
            stats: DeviceStats::default(),
            io_base,
            mem_base,
        })
    }
}

impl NetworkDriver for E1000Driver {
    fn name(&self) -> &'static str {
        "Intel e1000 Ethernet Controller"
    }

    fn mac_address(&self) -> [u8; 6] {
        self.mac_address
    }

    fn can_transmit(&self) -> bool {
        // TODO: Check transmit descriptor status
        true
    }

    fn can_receive(&self) -> bool {
        // TODO: Check receive descriptor status
        false
    }

    fn stats(&self) -> DeviceStats {
        self.stats.clone()
    }

    fn reset(&mut self) {
        // TODO: Implement device reset
        crate::arch::console::write_line("E1000: Resetting device");
    }
}

impl Device for E1000Driver {
    type RxToken<'a>
        = DriverRxToken
    where
        Self: 'a;
    type TxToken<'a>
        = DriverTxToken
    where
        Self: 'a;

    fn receive(&mut self, _timestamp: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        if self.can_receive() {
            // For now, return dummy tokens
            Some((
                DriverRxToken {
                    buffer: [0u8; 1514],
                    len: 64,
                },
                DriverTxToken {
                    buffer: [0u8; 1514],
                },
            ))
        } else {
            None
        }
    }

    fn transmit(&mut self, _timestamp: Instant) -> Option<Self::TxToken<'_>> {
        if self.can_transmit() {
            // For now, return dummy token
            Some(DriverTxToken {
                buffer: [0u8; 1514],
            })
        } else {
            None
        }
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ethernet;
        caps.max_transmission_unit = 1514; // Ethernet MTU + header
        caps.max_burst_size = Some(1);
        caps
    }
}

/// Virtio Network Driver
pub struct VirtioNetDriver {
    pci_device: PciDevice,
    mac_address: [u8; 6],
    stats: DeviceStats,
}

impl VirtioNetDriver {
    /// Create a new virtio-net driver from PCI device
    pub fn new(pci_device: PciDevice) -> Result<Self, &'static str> {
        if !pci_device.is_virtio_net() {
            return Err("Not a virtio-net device");
        }

        // TODO: Initialize virtio device

        Ok(VirtioNetDriver {
            pci_device,
            mac_address: [0x52, 0x54, 0x00, 0x12, 0x34, 0x57], // Default QEMU MAC
            stats: DeviceStats::default(),
        })
    }
}

impl NetworkDriver for VirtioNetDriver {
    fn name(&self) -> &'static str {
        "Virtio Network Device"
    }

    fn mac_address(&self) -> [u8; 6] {
        self.mac_address
    }

    fn can_transmit(&self) -> bool {
        // TODO: Check virtqueue status
        true
    }

    fn can_receive(&self) -> bool {
        // TODO: Check virtqueue status
        false
    }

    fn stats(&self) -> DeviceStats {
        self.stats.clone()
    }

    fn reset(&mut self) {
        // TODO: Implement device reset
        crate::arch::console::write_line("Virtio-net: Resetting device");
    }
}

impl Device for VirtioNetDriver {
    type RxToken<'a>
        = DriverRxToken
    where
        Self: 'a;
    type TxToken<'a>
        = DriverTxToken
    where
        Self: 'a;

    fn receive(&mut self, _timestamp: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        if self.can_receive() {
            // For now, return dummy tokens
            Some((
                DriverRxToken {
                    buffer: [0u8; 1514],
                    len: 64,
                },
                DriverTxToken {
                    buffer: [0u8; 1514],
                },
            ))
        } else {
            None
        }
    }

    fn transmit(&mut self, _timestamp: Instant) -> Option<Self::TxToken<'_>> {
        if self.can_transmit() {
            // For now, return dummy token
            Some(DriverTxToken {
                buffer: [0u8; 1514],
            })
        } else {
            None
        }
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ethernet;
        caps.max_transmission_unit = 1514; // Ethernet MTU + header
        caps.max_burst_size = Some(1);
        caps
    }
}

/// Loopback Network Driver
pub struct LoopbackDriver {
    stats: DeviceStats,
    receive_queue: alloc::collections::VecDeque<alloc::vec::Vec<u8>>,
}

impl LoopbackDriver {
    /// Create a new loopback driver
    pub fn new() -> Self {
        LoopbackDriver {
            stats: DeviceStats::default(),
            receive_queue: alloc::collections::VecDeque::new(),
        }
    }

    /// Queue a packet for reception (for loopback)
    fn queue_receive(&mut self, data: &[u8]) {
        let mut packet = alloc::vec::Vec::new();
        packet.extend_from_slice(data);
        self.receive_queue.push_back(packet);
        self.stats.rx_packets += 1;
        self.stats.rx_bytes += data.len() as u64;
    }
}

impl NetworkDriver for LoopbackDriver {
    fn name(&self) -> &'static str {
        "Loopback Interface"
    }

    fn mac_address(&self) -> [u8; 6] {
        [0x00, 0x00, 0x00, 0x00, 0x00, 0x00] // Loopback has no MAC
    }

    fn can_transmit(&self) -> bool {
        true // Loopback can always transmit
    }

    fn can_receive(&self) -> bool {
        !self.receive_queue.is_empty()
    }

    fn stats(&self) -> DeviceStats {
        self.stats.clone()
    }

    fn reset(&mut self) {
        self.receive_queue.clear();
        crate::arch::console::write_line("Loopback: Clearing receive queue");
    }
}

impl Device for LoopbackDriver {
    type RxToken<'a>
        = LoopbackRxToken
    where
        Self: 'a;
    type TxToken<'a>
        = LoopbackTxToken<'a>
    where
        Self: 'a;

    fn receive(&mut self, _timestamp: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        if let Some(packet) = self.receive_queue.pop_front() {
            Some((LoopbackRxToken { packet }, LoopbackTxToken { driver: self }))
        } else {
            None
        }
    }

    fn transmit(&mut self, _timestamp: Instant) -> Option<Self::TxToken<'_>> {
        Some(LoopbackTxToken { driver: self })
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ip; // Loopback uses IP medium, not Ethernet
        caps.max_transmission_unit = 65536; // Large MTU for loopback
        caps.max_burst_size = Some(16);
        caps
    }
}

/// Loopback RxToken
pub struct LoopbackRxToken {
    packet: alloc::vec::Vec<u8>,
}

impl RxToken for LoopbackRxToken {
    fn consume<R, F>(self, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        let mut buffer = self.packet;
        f(&mut buffer)
    }
}

/// Loopback TxToken
pub struct LoopbackTxToken<'a> {
    driver: &'a mut LoopbackDriver,
}

impl<'a> TxToken for LoopbackTxToken<'a> {
    fn consume<R, F>(self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        let mut buffer = vec![0u8; len];
        let result = f(&mut buffer);

        // For loopback, immediately queue the packet for reception
        self.driver.queue_receive(&buffer);
        self.driver.stats.tx_packets += 1;
        self.driver.stats.tx_bytes += len as u64;

        result
    }
}

/// Create a network driver from PCI device
pub fn create_driver(pci_device: PciDevice) -> Result<DriverType, &'static str> {
    if pci_device.is_e1000() {
        E1000Driver::new(pci_device).map(DriverType::E1000)
    } else if pci_device.is_virtio_net() {
        VirtioNetDriver::new(pci_device).map(DriverType::VirtioNet)
    } else {
        Err("Unsupported network device")
    }
}

/// Create a loopback driver
pub fn create_loopback_driver() -> DriverType {
    DriverType::Loopback(LoopbackDriver::new())
}
