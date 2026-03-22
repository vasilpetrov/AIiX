//! Network device driver abstraction
//!
//! This module provides a trait-based interface for network device drivers
//! and implementations for specific hardware (e1000, virtio-net).

use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::mem;
use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::time::Instant;

use super::pci::PciDevice;

/// E1000 Register Definitions
mod e1000_registers {
    // Control Registers
    pub const CTRL: u32 = 0x00000; // Device Control
    pub const STATUS: u32 = 0x00008; // Device Status

    // Receive Registers
    pub const RCTL: u32 = 0x00100; // Receive Control
    pub const RDBAL: u32 = 0x02800; // Receive Descriptor Base Address Low
    pub const RDBAH: u32 = 0x02804; // Receive Descriptor Base Address High
    pub const RDLEN: u32 = 0x02808; // Receive Descriptor Length
    pub const RDH: u32 = 0x02810; // Receive Descriptor Head
    pub const RDT: u32 = 0x02818; // Receive Descriptor Tail
    pub const RXDCTL: u32 = 0x02828; // Receive Descriptor Control

    // Transmit Registers
    pub const TCTL: u32 = 0x00400; // Transmit Control
    pub const TDBAL: u32 = 0x03800; // Transmit Descriptor Base Address Low
    pub const TDBAH: u32 = 0x03804; // Transmit Descriptor Base Address High
    pub const TDLEN: u32 = 0x03808; // Transmit Descriptor Length
    pub const TDH: u32 = 0x03810; // Transmit Descriptor Head
    pub const TDT: u32 = 0x03818; // Transmit Descriptor Tail
    pub const TXDCTL: u32 = 0x03828; // Transmit Descriptor Control

    // Interrupt Registers
    pub const ICR: u32 = 0x000C0; // Interrupt Cause Read
    pub const ICS: u32 = 0x000C8; // Interrupt Cause Set
    pub const IMS: u32 = 0x000D0; // Interrupt Mask Set/Read
    pub const IMC: u32 = 0x000D8; // Interrupt Mask Clear

    // MAC Address Registers
    pub const RAL0: u32 = 0x05400; // Receive Address Low (Register Array, index 0)
    pub const RAH0: u32 = 0x05404; // Receive Address High (Register Array, index 0)

    // Register Bit Definitions
    pub const CTRL_RST: u32 = 0x04000000; // Software Reset
    pub const RCTL_EN: u32 = 0x00000002; // Receiver Enable
    pub const TCTL_EN: u32 = 0x00000002; // Transmitter Enable
    pub const RAH0_AV: u32 = 0x80000000; // Address Valid

    // Descriptor Control Bits
    pub const TXD_CMD_EOP: u32 = 0x00000001; // End of Packet
    pub const TXD_CMD_IFCS: u32 = 0x00000002; // Insert FCS (CRC)
    pub const TXD_CMD_RS: u32 = 0x00000008; // Report Status
    pub const RXD_STAT_DD: u32 = 0x00000001; // Descriptor Done
    pub const RXD_STAT_EOP: u32 = 0x00000002; // End of Packet

    // Interrupt Bits
    pub const ICR_TXDW: u32 = 0x00000001; // Transmit Descriptor Written Back
    pub const ICR_TXQE: u32 = 0x00000002; // Transmit Queue Empty
    pub const ICR_LSC: u32 = 0x00000004; // Link Status Change
    pub const ICR_RXSEQ: u32 = 0x00000008; // Receive Sequence Error
    pub const ICR_RXDMT0: u32 = 0x00000010; // Receive Descriptor Minimum Threshold
    pub const ICR_RXO: u32 = 0x00000040; // Receiver Overrun
    pub const ICR_RXT0: u32 = 0x00000080; // Receiver Timer Interrupt
    pub const ICR_MDAC: u32 = 0x00000200; // MDIO Access Complete
    pub const ICR_RXCFG: u32 = 0x00000400; // Receive Configuration Change
    pub const ICR_PHYINT: u32 = 0x00001000; // PHY Interrupt
    pub const ICR_GPI_SDP6: u32 = 0x00002000; // General Purpose Input / SDP6
    pub const ICR_GPI_SDP7: u32 = 0x00004000; // General Purpose Input / SDP7
    pub const ICR_TXD_LOW: u32 = 0x00008000; // Transmit Descriptor Low Threshold
    pub const ICR_SRPD: u32 = 0x00010000; // Small Receive Packet Detected
}

/// Transmit Descriptor Structure (16 bytes)
#[repr(C, packed)]
pub struct TxDescriptor {
    pub buffer_addr: u64, // Physical address of data buffer
    pub length: u16,      // Length of data in buffer
    pub cso: u8,          // Checksum offset
    pub cmd: u8,          // Command field
    pub status: u8,       // Status field
    pub css: u8,          // Checksum start
    pub special: u16,     // Special field
}

/// Receive Descriptor Structure (16 bytes)
#[repr(C, packed)]
pub struct RxDescriptor {
    pub buffer_addr: u64, // Physical address of data buffer
    pub length: u16,      // Length of data received
    pub checksum: u16,    // Packet checksum
    pub status: u8,       // Status field
    pub errors: u8,       // Error field
    pub special: u16,     // Special field
}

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

    /// Poll for interrupts and process packets
    fn poll(&mut self) -> bool;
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

/// Interrupt statistics
#[derive(Debug, Clone, Default)]
pub struct InterruptStats {
    pub txdw_count: u64,   // Transmit descriptor written back
    pub txqe_count: u64,   // Transmit queue empty
    pub lsc_count: u64,    // Link status change
    pub rxseq_count: u64,  // Receive sequence error
    pub rxdmt0_count: u64, // Receive descriptor minimum threshold
    pub rxo_count: u64,    // Receiver overrun
    pub rxt0_count: u64,   // Receiver timer interrupt
    pub mdac_count: u64,   // MDIO access complete
    pub rxcfg_count: u64,  // Receive configuration change
    pub phyint_count: u64, // PHY interrupt
    pub other_count: u64,  // Other interrupts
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

    fn poll(&mut self) -> bool {
        match self {
            DriverType::E1000(driver) => driver.poll(),
            DriverType::VirtioNet(driver) => false, // Not implemented for virtio-net
            DriverType::Loopback(driver) => false,  // Loopback doesn't need polling
            DriverType::Unknown => false,
        }
    }
}

impl DriverType {
    /// Test packet transmission (for debugging)
    pub fn test_transmit(&mut self) -> Result<(), &'static str> {
        match self {
            DriverType::E1000(driver) => driver.test_transmit_packet(),
            DriverType::VirtioNet(_) => Err("Virtio-net transmission test not implemented"),
            DriverType::Loopback(_) => Err("Loopback transmission test not implemented"),
            DriverType::Unknown => Err("Unknown driver type"),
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
                .map(|(rx, tx)| (UnifiedRxToken::E1000(rx), UnifiedTxToken::E1000(tx))),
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
            DriverType::E1000(driver) => driver.transmit(timestamp).map(UnifiedTxToken::E1000),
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
    E1000(E1000RxToken),
    Loopback(LoopbackRxToken),
}

impl RxToken for UnifiedRxToken {
    fn consume<R, F>(self, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        match self {
            UnifiedRxToken::Driver(token) => token.consume(f),
            UnifiedRxToken::E1000(token) => token.consume(f),
            UnifiedRxToken::Loopback(token) => token.consume(f),
        }
    }
}

/// Unified TxToken enum for all driver types
pub enum UnifiedTxToken<'a> {
    Driver(DriverTxToken),
    E1000(E1000TxToken),
    Loopback(LoopbackTxToken<'a>),
}

impl<'a> TxToken for UnifiedTxToken<'a> {
    fn consume<R, F>(self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        match self {
            UnifiedTxToken::Driver(token) => token.consume(len, f),
            UnifiedTxToken::E1000(token) => token.consume(len, f),
            UnifiedTxToken::Loopback(token) => token.consume(len, f),
        }
    }
}

/// Generic RxToken for drivers (placeholder)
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

/// Generic TxToken for drivers (placeholder)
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

/// E1000 RxToken - contains received packet data
pub struct E1000RxToken {
    packet: Vec<u8>,
}

impl RxToken for E1000RxToken {
    fn consume<R, F>(mut self, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        f(&mut self.packet)
    }
}

/// E1000 TxToken - provides buffer to fill and transmit
pub struct E1000TxToken {
    driver: *mut E1000Driver,
    buffer: [u8; 1514],
}

// SAFETY: E1000TxToken is only used while the driver is alive
// and we ensure proper synchronization
unsafe impl Send for E1000TxToken {}

impl E1000TxToken {
    /// Create a new TxToken
    fn new(driver: &mut E1000Driver) -> Self {
        E1000TxToken {
            driver: driver as *mut E1000Driver,
            buffer: [0u8; 1514],
        }
    }
}

impl TxToken for E1000TxToken {
    fn consume<R, F>(mut self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        // Let smoltcp fill the buffer
        let result = f(&mut self.buffer[..len]);

        // Transmit the packet
        unsafe {
            if let Some(driver) = self.driver.as_mut() {
                let _ = driver.transmit_packet(&self.buffer[..len]);
            }
        }

        result
    }
}

/// Intel e1000 Network Driver
pub struct E1000Driver {
    pci_device: PciDevice,
    mac_address: [u8; 6],
    stats: DeviceStats,
    io_base: u32,
    mem_base: u32,
    // Descriptor ring fields
    tx_descriptors: Option<&'static mut [TxDescriptor]>,
    rx_descriptors: Option<&'static mut [RxDescriptor]>,
    tx_buffers: Option<&'static mut [[u8; 2048]]>, // 2KB buffers for transmission
    rx_buffers: Option<&'static mut [[u8; 2048]]>, // 2KB buffers for reception
    tx_head: usize,
    tx_tail: usize,
    rx_head: usize,
    rx_tail: usize,
    descriptor_ring_size: usize,
    // Interrupt fields
    interrupt_enabled: bool,
    interrupt_stats: InterruptStats,
}

/// Helper function to allocate DMA memory (simplified - uses regular heap)
/// In a real system, this would allocate physically contiguous memory
fn allocate_dma_memory<T>(count: usize) -> Option<&'static mut [T]> {
    let size = mem::size_of::<T>() * count;
    let layout = core::alloc::Layout::from_size_align(size, 16).ok()?;

    unsafe {
        let ptr = alloc::alloc::alloc(layout) as *mut T;
        if ptr.is_null() {
            return None;
        }

        // Zero the memory
        core::ptr::write_bytes(ptr as *mut u8, 0, size);

        Some(core::slice::from_raw_parts_mut(ptr, count))
    }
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

        crate::arch::console::write_line(&format!(
            "E1000: BAR0=0x{:08X}, BAR1=0x{:08X}",
            bar0, bar1
        ));
        crate::arch::console::write_line(&format!(
            "E1000: io_base=0x{:08X}, mem_base=0x{:08X}",
            io_base, mem_base
        ));

        let mut driver = E1000Driver {
            pci_device,
            mac_address: [0x52, 0x54, 0x00, 0x12, 0x34, 0x56], // Default QEMU MAC
            stats: DeviceStats::default(),
            io_base,
            mem_base,
            // Descriptor ring fields
            tx_descriptors: None,
            rx_descriptors: None,
            tx_buffers: None,
            rx_buffers: None,
            tx_head: 0,
            tx_tail: 0,
            rx_head: 0,
            rx_tail: 0,
            descriptor_ring_size: 16, // Reduced from 64 to 16 to save memory
            // Interrupt fields
            interrupt_enabled: false,
            interrupt_stats: InterruptStats::default(),
        };

        // Initialize the device
        driver.init()?;

        Ok(driver)
    }

    /// Read a 32-bit register from the device
    fn read_reg(&self, reg: u16) -> u32 {
        unsafe {
            let ptr = (self.io_base as *mut u32).add(reg as usize);
            ptr.read_volatile()
        }
    }

    /// Write a 32-bit register to the device
    fn write_reg(&mut self, reg: u16, value: u32) {
        unsafe {
            let ptr = (self.io_base as *mut u32).add(reg as usize);
            ptr.write_volatile(value);
        }
    }

    /// Initialize the e1000 device
    fn init(&mut self) -> Result<(), &'static str> {
        crate::arch::console::write_line("E1000: Initializing device...");

        // Reset the device
        self.reset_device();

        // Read MAC address from device registers
        self.read_mac_address()?;

        crate::arch::console::write_line(&format!(
            "E1000: MAC address: {:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            self.mac_address[0],
            self.mac_address[1],
            self.mac_address[2],
            self.mac_address[3],
            self.mac_address[4],
            self.mac_address[5]
        ));

        // Initialize descriptor rings
        self.init_descriptor_rings()?;

        // Enable transmitter and receiver
        self.enable_transmitter();
        self.enable_receiver();

        crate::arch::console::write_line("E1000: Device initialized successfully");
        Ok(())
    }

    /// Initialize transmit and receive descriptor rings
    fn init_descriptor_rings(&mut self) -> Result<(), &'static str> {
        crate::arch::console::write_line("E1000: Initializing descriptor rings...");

        // Allocate transmit descriptors
        let tx_desc = allocate_dma_memory::<TxDescriptor>(self.descriptor_ring_size)
            .ok_or("Failed to allocate TX descriptors")?;
        let tx_desc_ptr = tx_desc.as_ptr() as u64;
        self.tx_descriptors = Some(tx_desc);

        // Allocate receive descriptors
        let rx_desc = allocate_dma_memory::<RxDescriptor>(self.descriptor_ring_size)
            .ok_or("Failed to allocate RX descriptors")?;
        let rx_desc_ptr = rx_desc.as_ptr() as u64;
        self.rx_descriptors = Some(rx_desc);

        // Allocate transmit buffers
        let tx_bufs = allocate_dma_memory::<[u8; 2048]>(self.descriptor_ring_size)
            .ok_or("Failed to allocate TX buffers")?;
        let tx_bufs_ptr = tx_bufs.as_ptr() as u64;
        self.tx_buffers = Some(tx_bufs);

        // Allocate receive buffers
        let rx_bufs = allocate_dma_memory::<[u8; 2048]>(self.descriptor_ring_size)
            .ok_or("Failed to allocate RX buffers")?;
        let rx_bufs_ptr = rx_bufs.as_ptr() as u64;
        self.rx_buffers = Some(rx_bufs);

        crate::arch::console::write_line(&format!(
            "E1000: Memory allocated - TX desc: 0x{:016X}, RX desc: 0x{:016X}",
            tx_desc_ptr, rx_desc_ptr
        ));

        // Initialize transmit descriptors
        if let Some(descriptors) = &mut self.tx_descriptors {
            if let Some(buffers) = &self.tx_buffers {
                for i in 0..self.descriptor_ring_size {
                    descriptors[i].buffer_addr = buffers[i].as_ptr() as u64;
                    descriptors[i].length = 0;
                    descriptors[i].cmd = 0;
                    descriptors[i].status = 0;
                }
            }
        }

        // Initialize receive descriptors
        if let Some(descriptors) = &mut self.rx_descriptors {
            if let Some(buffers) = &self.rx_buffers {
                for i in 0..self.descriptor_ring_size {
                    descriptors[i].buffer_addr = buffers[i].as_ptr() as u64;
                    descriptors[i].length = 2048; // Buffer size
                    descriptors[i].status = 0;
                }
            }
        }

        // Setup transmit descriptor ring in hardware
        self.write_reg(
            e1000_registers::TDBAL as u16,
            (tx_desc_ptr & 0xFFFFFFFF) as u32,
        );
        self.write_reg(e1000_registers::TDBAH as u16, (tx_desc_ptr >> 32) as u32);
        self.write_reg(
            e1000_registers::TDLEN as u16,
            (self.descriptor_ring_size * mem::size_of::<TxDescriptor>()) as u32,
        );
        self.write_reg(e1000_registers::TDH as u16, 0);
        self.write_reg(e1000_registers::TDT as u16, 0);

        // Setup receive descriptor ring in hardware
        self.write_reg(
            e1000_registers::RDBAL as u16,
            (rx_desc_ptr & 0xFFFFFFFF) as u32,
        );
        self.write_reg(e1000_registers::RDBAH as u16, (rx_desc_ptr >> 32) as u32);
        self.write_reg(
            e1000_registers::RDLEN as u16,
            (self.descriptor_ring_size * mem::size_of::<RxDescriptor>()) as u32,
        );
        self.write_reg(e1000_registers::RDH as u16, 0);
        self.write_reg(
            e1000_registers::RDT as u16,
            (self.descriptor_ring_size - 1) as u32,
        );

        crate::arch::console::write_line(&format!(
            "E1000: Descriptor rings initialized (size={})",
            self.descriptor_ring_size
        ));

        // Enable interrupts for important events
        self.enable_interrupts();

        Ok(())
    }

    /// Enable E1000 interrupts
    fn enable_interrupts(&mut self) {
        // Clear any pending interrupts
        self.read_reg(e1000_registers::ICR as u16);

        // Enable important interrupts:
        // - TXDW: Transmit descriptor written back (transmission complete)
        // - LSC: Link status change
        // - RXO: Receiver overrun
        // - RXT0: Receiver timer interrupt
        let mask = e1000_registers::ICR_TXDW
            | e1000_registers::ICR_LSC
            | e1000_registers::ICR_RXO
            | e1000_registers::ICR_RXT0;

        self.write_reg(e1000_registers::IMS as u16, mask);
        self.interrupt_enabled = true;

        crate::arch::console::write_line(&format!(
            "E1000: Interrupts enabled (mask=0x{:08X})",
            mask
        ));
    }

    /// Disable E1000 interrupts
    fn disable_interrupts(&mut self) {
        // Disable all interrupts
        self.write_reg(e1000_registers::IMC as u16, 0xFFFFFFFF);
        self.interrupt_enabled = false;
        crate::arch::console::write_line("E1000: Interrupts disabled");
    }

    /// Check and handle pending interrupts (polling mode)
    pub fn check_interrupts(&mut self) -> bool {
        if !self.interrupt_enabled {
            return false;
        }

        let icr = self.read_reg(e1000_registers::ICR as u16);
        if icr == 0 {
            return false;
        }

        // Handle interrupts
        self.handle_interrupts(icr);
        true
    }

    /// Handle interrupt causes
    fn handle_interrupts(&mut self, icr: u32) {
        // Update statistics based on interrupt causes
        if (icr & e1000_registers::ICR_TXDW) != 0 {
            self.interrupt_stats.txdw_count += 1;
            crate::arch::console::write_line("E1000: Interrupt - Transmit descriptor written back");
            self.handle_tx_complete();
        }

        if (icr & e1000_registers::ICR_TXQE) != 0 {
            self.interrupt_stats.txqe_count += 1;
            crate::arch::console::write_line("E1000: Interrupt - Transmit queue empty");
        }

        if (icr & e1000_registers::ICR_LSC) != 0 {
            self.interrupt_stats.lsc_count += 1;
            crate::arch::console::write_line("E1000: Interrupt - Link status changed");
            self.handle_link_status_change();
        }

        if (icr & e1000_registers::ICR_RXO) != 0 {
            self.interrupt_stats.rxo_count += 1;
            crate::arch::console::write_line("E1000: Interrupt - Receiver overrun");
            self.stats.rx_errors += 1;
        }

        if (icr & e1000_registers::ICR_RXT0) != 0 {
            self.interrupt_stats.rxt0_count += 1;
            crate::arch::console::write_line("E1000: Interrupt - Receiver timer");
            self.handle_rx_timer();
        }

        // Handle other interrupts
        let other_mask = icr
            & !(e1000_registers::ICR_TXDW
                | e1000_registers::ICR_TXQE
                | e1000_registers::ICR_LSC
                | e1000_registers::ICR_RXO
                | e1000_registers::ICR_RXT0);

        if other_mask != 0 {
            self.interrupt_stats.other_count += 1;
            crate::arch::console::write_line(&format!(
                "E1000: Other interrupts: 0x{:08X}",
                other_mask
            ));
        }
    }

    /// Handle transmit completion interrupt
    fn handle_tx_complete(&mut self) {
        // Reclaim completed transmit descriptors
        self.reclaim_tx_descriptors();
        crate::arch::console::write_line(&format!(
            "E1000: TX complete - reclaimed descriptors, head={}",
            self.tx_head
        ));
    }

    /// Handle link status change interrupt
    fn handle_link_status_change(&mut self) {
        // Check and update link status
        let status = self.read_reg(e1000_registers::STATUS as u16);
        let link_up = (status & 0x00000002) != 0; // LINK_UP bit

        if link_up {
            crate::arch::console::write_line("E1000: Link is UP");
        } else {
            crate::arch::console::write_line("E1000: Link is DOWN");
        }
    }

    /// Handle receiver timer interrupt
    fn handle_rx_timer(&mut self) {
        // Check for received packets
        crate::arch::console::write_line("E1000: RX timer - checking for packets");
    }

    /// Poll for interrupts and handle them
    pub fn poll(&mut self) -> bool {
        self.check_interrupts()
    }

    /// Get interrupt statistics
    pub fn interrupt_stats(&self) -> &InterruptStats {
        &self.interrupt_stats
    }

    /// Reset interrupt statistics
    pub fn reset_interrupt_stats(&mut self) {
        self.interrupt_stats = InterruptStats::default();
    }

    /// Set interrupt callback (placeholder for future interrupt integration)
    pub fn set_interrupt_callback<F>(&mut self, _callback: F)
    where
        F: FnMut() + 'static,
    {
        // TODO: Implement proper interrupt callback mechanism
        // This would be called from an actual interrupt handler
        crate::arch::console::write_line("E1000: Interrupt callback set (not yet implemented)");
    }

    /// Get whether interrupts are enabled
    pub fn interrupts_enabled(&self) -> bool {
        self.interrupt_enabled
    }

    /// Enable or disable interrupts
    pub fn set_interrupts_enabled(&mut self, enabled: bool) {
        if enabled {
            self.enable_interrupts();
        } else {
            self.disable_interrupts();
        }
    }

    /// Reset the e1000 device
    fn reset_device(&mut self) {
        crate::arch::console::write_line("E1000: Starting device reset...");

        // Set Device Control Register (CTRL) reset bit
        let ctrl = self.read_reg(e1000_registers::CTRL as u16);
        crate::arch::console::write_line(&format!("E1000: CTRL before reset: 0x{:08X}", ctrl));

        self.write_reg(
            e1000_registers::CTRL as u16,
            ctrl | e1000_registers::CTRL_RST,
        );
        crate::arch::console::write_line("E1000: Set reset bit");

        // Wait for reset to complete (poll RST bit)
        let mut timeout = 100000;
        while timeout > 0 {
            let ctrl = self.read_reg(e1000_registers::CTRL as u16);
            if (ctrl & e1000_registers::CTRL_RST) == 0 {
                crate::arch::console::write_line(&format!(
                    "E1000: Reset cleared at timeout {}",
                    timeout
                ));
                break;
            }
            timeout -= 1;
        }

        if timeout == 0 {
            crate::arch::console::write_line("E1000: Reset timeout");
        } else {
            crate::arch::console::write_line("E1000: Reset complete");
        }
    }

    /// Read MAC address from device registers
    fn read_mac_address(&mut self) -> Result<(), &'static str> {
        // Read MAC address from RAL0 and RAH0 registers
        let ral = self.read_reg(e1000_registers::RAL0 as u16);
        let rah = self.read_reg(e1000_registers::RAH0 as u16);

        crate::arch::console::write_line(&format!("E1000: RAL0=0x{:08X}, RAH0=0x{:08X}", ral, rah));

        // Check if address is valid
        if (rah & e1000_registers::RAH0_AV) == 0 {
            crate::arch::console::write_line(
                "E1000: MAC address not valid in registers, using default",
            );
            // Use default QEMU MAC address
            self.mac_address = [0x52, 0x54, 0x00, 0x12, 0x34, 0x56];
        } else {
            // Extract MAC address bytes
            self.mac_address[0] = (ral & 0xFF) as u8;
            self.mac_address[1] = ((ral >> 8) & 0xFF) as u8;
            self.mac_address[2] = ((ral >> 16) & 0xFF) as u8;
            self.mac_address[3] = ((ral >> 24) & 0xFF) as u8;
            self.mac_address[4] = (rah & 0xFF) as u8;
            self.mac_address[5] = ((rah >> 8) & 0xFF) as u8;
        }

        Ok(())
    }

    /// Enable transmitter
    fn enable_transmitter(&mut self) {
        // Configure TCTL register
        // Enable transmitter, pad short packets, collision threshold = 15, collision distance = 63
        let tctl = e1000_registers::TCTL_EN | 0x00000100 | (15 << 4) | (63 << 12);
        self.write_reg(e1000_registers::TCTL as u16, tctl);

        // Configure TXDCTL register
        // Enable descriptor prefetching
        self.write_reg(e1000_registers::TXDCTL as u16, 0x01010000);

        crate::arch::console::write_line("E1000: Transmitter enabled with descriptor rings");
    }

    /// Enable receiver
    fn enable_receiver(&mut self) {
        // Configure RCTL register
        // Enable receiver, accept broadcast packets, strip Ethernet CRC, buffer size = 2048
        let rctl = e1000_registers::RCTL_EN | 0x00000001 | 0x00000010 | (1 << 16);
        self.write_reg(e1000_registers::RCTL as u16, rctl);

        // Configure RXDCTL register
        // Enable descriptor prefetching
        self.write_reg(e1000_registers::RXDCTL as u16, 0x01010000);

        crate::arch::console::write_line("E1000: Receiver enabled with descriptor rings");
    }

    /// Transmit a packet using descriptor rings
    pub fn transmit_packet(&mut self, packet: &[u8]) -> Result<(), &'static str> {
        crate::arch::console::write_line(&format!(
            "E1000: transmit_packet called, {} bytes",
            packet.len()
        ));

        // Debug: Show first 14 bytes (Ethernet header)
        if packet.len() >= 14 {
            crate::arch::console::write_line(&format!(
                "E1000: Ethernet header: {:02X?}",
                &packet[0..14]
            ));

            // Parse destination MAC (first 6 bytes)
            let dest_mac = &packet[0..6];
            crate::arch::console::write_line(&format!(
                "E1000: Destination MAC: {:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                dest_mac[0], dest_mac[1], dest_mac[2], dest_mac[3], dest_mac[4], dest_mac[5]
            ));

            // Parse source MAC (next 6 bytes)
            let src_mac = &packet[6..12];
            crate::arch::console::write_line(&format!(
                "E1000: Source MAC: {:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                src_mac[0], src_mac[1], src_mac[2], src_mac[3], src_mac[4], src_mac[5]
            ));

            // Parse EtherType (next 2 bytes)
            let ethertype = u16::from_be_bytes([packet[12], packet[13]]);
            crate::arch::console::write_line(&format!("E1000: EtherType: 0x{:04X}", ethertype));
        }

        if packet.len() > 2048 {
            return Err("Packet too large");
        }

        // Check if we have a free transmit descriptor
        let next_tail = (self.tx_tail + 1) % self.descriptor_ring_size;
        if next_tail == self.tx_head {
            // Try to reclaim completed descriptors
            self.reclaim_tx_descriptors();

            // Check again
            let next_tail = (self.tx_tail + 1) % self.descriptor_ring_size;
            if next_tail == self.tx_head {
                crate::arch::console::write_line("E1000: No free transmit descriptors");
                return Err("No free transmit descriptors");
            }
        }

        // Get current descriptor and buffer
        let tx_desc = self.tx_descriptors.as_mut().unwrap();
        let tx_bufs = self.tx_buffers.as_mut().unwrap();

        // Copy packet data to buffer
        tx_bufs[self.tx_tail][..packet.len()].copy_from_slice(packet);

        // Setup descriptor
        tx_desc[self.tx_tail].length = packet.len() as u16;
        tx_desc[self.tx_tail].cmd = (e1000_registers::TXD_CMD_EOP
            | e1000_registers::TXD_CMD_IFCS
            | e1000_registers::TXD_CMD_RS) as u8;
        tx_desc[self.tx_tail].status = 0;

        // Update tail pointer
        self.tx_tail = next_tail;
        self.write_reg(e1000_registers::TDT as u16, self.tx_tail as u32);

        // Update statistics
        self.stats.tx_packets += 1;
        self.stats.tx_bytes += packet.len() as u64;

        crate::arch::console::write_line(&format!(
            "E1000: Packet queued for transmission, TX tail: {}",
            self.tx_tail
        ));

        Ok(())
    }

    /// Reclaim completed transmit descriptors
    fn reclaim_tx_descriptors(&mut self) {
        let tx_desc = self.tx_descriptors.as_mut().unwrap();

        // Check descriptors from tx_head to tx_tail
        while self.tx_head != self.tx_tail {
            // Check if descriptor has been written back (status bit 0)
            if (tx_desc[self.tx_head].status & 0x01) == 0 {
                break; // Descriptor not yet completed
            }

            // Descriptor completed, reclaim it
            self.tx_head = (self.tx_head + 1) % self.descriptor_ring_size;
        }

        // Update hardware head pointer if we reclaimed any descriptors
        if self.tx_head != self.read_reg(e1000_registers::TDH as u16) as usize {
            self.write_reg(e1000_registers::TDH as u16, self.tx_head as u32);
        }
    }

    /// Simple test packet transmission using descriptor rings
    pub fn test_transmit_packet(&mut self) -> Result<(), &'static str> {
        crate::arch::console::write_line(
            "E1000: Testing packet transmission with descriptor rings...",
        );

        // Create a simple test packet (ARP request or similar)
        let mut test_packet = [0u8; 64];

        // Destination MAC: Broadcast
        test_packet[0] = 0xFF;
        test_packet[1] = 0xFF;
        test_packet[2] = 0xFF;
        test_packet[3] = 0xFF;
        test_packet[4] = 0xFF;
        test_packet[5] = 0xFF;

        // Source MAC: Our MAC address
        test_packet[6] = self.mac_address[0];
        test_packet[7] = self.mac_address[1];
        test_packet[8] = self.mac_address[2];
        test_packet[9] = self.mac_address[3];
        test_packet[10] = self.mac_address[4];
        test_packet[11] = self.mac_address[5];

        // EtherType: ARP (0x0806)
        test_packet[12] = 0x08;
        test_packet[13] = 0x06;

        // Fill rest with test data
        for i in 14..test_packet.len() {
            test_packet[i] = (i % 256) as u8;
        }

        crate::arch::console::write_line(&format!(
            "E1000: Test packet created ({} bytes)",
            test_packet.len()
        ));

        // Transmit the packet using descriptor rings
        self.transmit_packet(&test_packet)?;

        crate::arch::console::write_line("E1000: Packet transmitted via descriptor rings");
        Ok(())
    }

    /// Check for received packets
    pub fn receive_packet(&mut self) -> Option<Vec<u8>> {
        let rx_desc = self.rx_descriptors.as_mut().unwrap();
        let rx_bufs = self.rx_buffers.as_mut().unwrap();

        // Check if we have a received packet
        let next_head = (self.rx_head + 1) % self.descriptor_ring_size;
        if next_head == self.rx_tail {
            crate::arch::console::write_line(
                "E1000: receive_packet: No packets available (ring empty)",
            );
            return None; // No packets available
        }

        // Check if descriptor is done
        if (rx_desc[self.rx_head].status as u32 & e1000_registers::RXD_STAT_DD) == 0 {
            crate::arch::console::write_line("E1000: receive_packet: Descriptor not ready");
            return None; // Descriptor not ready
        }

        // Check for errors
        if rx_desc[self.rx_head].errors != 0 {
            crate::arch::console::write_line(&format!(
                "E1000: Receive error: 0x{:02X}",
                rx_desc[self.rx_head].errors
            ));
            self.stats.rx_errors += 1;

            // Recycle the descriptor
            rx_desc[self.rx_head].status = 0;
            self.rx_head = next_head;
            self.write_reg(e1000_registers::RDH as u16, self.rx_head as u32);
            return None;
        }

        // Get packet length
        let packet_len = rx_desc[self.rx_head].length as usize;
        if packet_len == 0 || packet_len > 2048 {
            crate::arch::console::write_line(&format!(
                "E1000: Invalid packet length: {}",
                packet_len
            ));

            // Recycle the descriptor
            rx_desc[self.rx_head].status = 0;
            self.rx_head = next_head;
            self.write_reg(e1000_registers::RDH as u16, self.rx_head as u32);
            return None;
        }

        // Copy packet data
        let mut packet = Vec::with_capacity(packet_len);
        packet.extend_from_slice(&rx_bufs[self.rx_head][..packet_len]);

        // Update statistics
        self.stats.rx_packets += 1;
        self.stats.rx_bytes += packet_len as u64;

        crate::arch::console::write_line(&format!("E1000: Received packet: {} bytes", packet_len));

        // Recycle the descriptor
        rx_desc[self.rx_head].status = 0;
        self.rx_head = next_head;
        self.write_reg(e1000_registers::RDH as u16, self.rx_head as u32);

        Some(packet)
    }

    /// Check if device can transmit (internal method)
    fn tx_available(&self) -> bool {
        let next_tail = (self.tx_tail + 1) % self.descriptor_ring_size;
        next_tail != self.tx_head
    }

    /// Check if device has packets to receive (internal method)
    fn rx_available(&self) -> bool {
        let next_head = (self.rx_head + 1) % self.descriptor_ring_size;
        if next_head == self.rx_tail {
            return false;
        }

        if let Some(rx_desc) = &self.rx_descriptors {
            (rx_desc[self.rx_head].status as u32 & e1000_registers::RXD_STAT_DD) != 0
        } else {
            false
        }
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
        // Check descriptor ring availability
        self.tx_available()
    }

    fn can_receive(&self) -> bool {
        // Check for received packets
        self.rx_available()
    }

    fn stats(&self) -> DeviceStats {
        self.stats.clone()
    }

    fn reset(&mut self) {
        crate::arch::console::write_line("E1000: Resetting device");
        self.reset_device();
    }

    fn poll(&mut self) -> bool {
        self.poll()
    }
}

impl Device for E1000Driver {
    type RxToken<'a>
        = E1000RxToken
    where
        Self: 'a;
    type TxToken<'a>
        = E1000TxToken
    where
        Self: 'a;

    fn receive(&mut self, _timestamp: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        // Check for received packets
        if let Some(packet) = self.receive_packet() {
            // Return RxToken with the packet and a TxToken for response
            Some((E1000RxToken { packet }, E1000TxToken::new(self)))
        } else {
            None
        }
    }

    fn transmit(&mut self, _timestamp: Instant) -> Option<Self::TxToken<'_>> {
        if self.can_transmit() {
            Some(E1000TxToken::new(self))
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

    fn poll(&mut self) -> bool {
        false // Virtio-net doesn't have interrupt polling implemented yet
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

    fn poll(&mut self) -> bool {
        false // Loopback doesn't need interrupt polling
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
