//! Network interface management and smoltcp integration
//!
//! This module provides network interface management and integrates
//! with the smoltcp TCP/IP stack.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use smoltcp::iface::{Config, Interface, SocketSet};

use smoltcp::time::Instant;
use smoltcp::wire::{EthernetAddress, HardwareAddress, IpAddress, IpCidr, Ipv4Address};

use super::driver::{create_driver, create_loopback_driver, DriverType, NetworkDriver};
use super::pci::PciDevice;

/// Network interface structure
pub struct NetworkInterface {
    pub name: &'static str,
    pub driver: DriverType,
    pub iface: Option<Interface>,
    pub sockets: Option<SocketSet<'static>>,
    pub ip_address: Option<IpCidr>,
    pub gateway: Option<IpAddress>,
    /// ICMP ping socket handle
    pub ping_socket_handle: Option<smoltcp::iface::SocketHandle>,
}

impl NetworkInterface {
    /// Create a new network interface from PCI device
    pub fn new(pci_device: PciDevice) -> Result<Self, &'static str> {
        let driver = create_driver(pci_device.clone())?;
        let name = driver.name();

        crate::arch::console::write_line(&format!("Creating network interface: {}", name));

        Ok(NetworkInterface {
            name,
            driver,
            iface: None,
            sockets: None,
            ip_address: None,
            gateway: None,
            ping_socket_handle: None,
        })
    }

    /// Create a loopback interface
    pub fn new_loopback() -> Self {
        let driver = create_loopback_driver();
        let name = "lo";

        crate::arch::console::write_line(&format!("Creating loopback interface: {}", name));

        NetworkInterface {
            name,
            driver,
            iface: None,
            sockets: None,
            ip_address: None,
            gateway: None,
            ping_socket_handle: None,
        }
    }

    /// Initialize the network interface with smoltcp
    pub fn init(&mut self) -> Result<(), &'static str> {
        if self.name == "lo" {
            // Loopback interface configuration
            crate::arch::console::write_line("  Type: Loopback");

            // Create interface configuration for loopback (no hardware address)
            let config = Config::new(HardwareAddress::Ip);

            // Create network interface
            let mut iface = Interface::new(config, &mut self.driver, Instant::from_millis(0));

            // Configure loopback IP address (127.0.0.1/8)
            let loopback_ip = IpCidr::new(IpAddress::v4(127, 0, 0, 1), 8);
            iface.update_ip_addrs(|addrs| {
                addrs.push(loopback_ip).unwrap();
            });

            // Loopback doesn't need a gateway
            self.iface = Some(iface);
            self.sockets = Some(SocketSet::new(Vec::new()));
            self.ip_address = Some(loopback_ip);
            self.gateway = None;

            crate::arch::console::write_line(&format!(
                "  IP: {}/8",
                Ipv4Address::new(127, 0, 0, 1)
            ));
        } else {
            // Regular Ethernet interface
            // Get MAC address from driver
            let mac_addr = self.driver.mac_address();
            let ethernet_addr = EthernetAddress(mac_addr);

            crate::arch::console::write_line(&format!(
                "  MAC: {:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                mac_addr[0], mac_addr[1], mac_addr[2], mac_addr[3], mac_addr[4], mac_addr[5]
            ));

            // Create interface configuration
            let config = Config::new(ethernet_addr.into());

            // Create network interface
            let mut iface = Interface::new(config, &mut self.driver, Instant::from_millis(0));

            // Configure default IP address (DHCP would set this later)
            let default_ip = IpCidr::new(IpAddress::v4(10, 0, 2, 15), 24); // QEMU default
            iface.update_ip_addrs(|addrs| {
                addrs.push(default_ip).unwrap();
            });

            // Set default gateway (QEMU default)
            let default_gateway = Ipv4Address::new(10, 0, 2, 2);
            iface
                .routes_mut()
                .add_default_ipv4_route(default_gateway)
                .unwrap();

            self.iface = Some(iface);
            self.sockets = Some(SocketSet::new(Vec::new()));
            self.ip_address = Some(default_ip);
            self.gateway = Some(IpAddress::v4(10, 0, 2, 2));

            crate::arch::console::write_line(&format!(
                "  IP: {}/24",
                Ipv4Address::new(10, 0, 2, 15)
            ));
            crate::arch::console::write_line(&format!(
                "  Gateway: {}",
                Ipv4Address::new(10, 0, 2, 2)
            ));
        }

        Ok(())
    }

    /// Poll the network interface for incoming packets
    pub fn poll(&mut self) -> Result<(), &'static str> {
        if let (Some(ref mut iface), Some(ref mut sockets)) = (&mut self.iface, &mut self.sockets) {
            let timestamp = Instant::from_millis(0);

            // Poll the interface
            iface.poll(timestamp, &mut self.driver, sockets);

            // Process sockets
            // TODO: Handle socket events

            Ok(())
        } else {
            Err("Interface not initialized")
        }
    }

    /// Get the IP address as string
    pub fn ip_address_str(&self) -> String {
        match self.ip_address {
            Some(addr) => format!("{}", addr),
            None => "No IP address".to_string(),
        }
    }

    /// Get the gateway as string
    pub fn gateway_str(&self) -> String {
        match self.gateway {
            Some(addr) => format!("{}", addr),
            None => "No gateway".to_string(),
        }
    }

    /// Get interface statistics
    pub fn stats(&self) -> String {
        let driver_stats = self.driver.stats();
        format!(
            "TX: {} packets, {} bytes, RX: {} packets, {} bytes",
            driver_stats.tx_packets,
            driver_stats.tx_bytes,
            driver_stats.rx_packets,
            driver_stats.rx_bytes
        )
    }

    /// Test packet transmission on this interface
    pub fn test_transmission(&mut self) -> Result<(), &'static str> {
        self.driver.test_transmit()
    }

    /// Create an ICMP echo socket for ping testing
    pub fn create_ping_socket(&mut self) -> Result<(), &'static str> {
        if let (Some(ref mut iface), Some(ref mut sockets)) = (&mut self.iface, &mut self.sockets) {
            // Create ICMP socket for ping (echo request/response)
            use smoltcp::socket::icmp;

            // Create ICMP socket buffer
            let icmp_rx_buffer =
                icmp::PacketBuffer::new(vec![icmp::PacketMetadata::EMPTY; 4], vec![0; 256]);
            let icmp_tx_buffer =
                icmp::PacketBuffer::new(vec![icmp::PacketMetadata::EMPTY; 4], vec![0; 256]);

            let icmp_socket = icmp::Socket::new(icmp_rx_buffer, icmp_tx_buffer);

            // Add socket to socket set
            let handle = sockets.add(icmp_socket);

            // Store the handle for later use
            self.ping_socket_handle = Some(handle);

            crate::arch::console::write_line(&format!(
                "ICMP ping socket created (handle={:?})",
                handle
            ));

            Ok(())
        } else {
            Err("Interface not initialized")
        }
    }

    /// Send a ping (ICMP echo request)
    pub fn send_ping(&mut self, dest: IpAddress) -> Result<(), &'static str> {
        if let (Some(ref mut iface), Some(ref mut sockets)) = (&mut self.iface, &mut self.sockets) {
            let timestamp = Instant::from_millis(0);

            // Get ping socket handle
            let handle = self.ping_socket_handle.ok_or("Ping socket not created")?;

            // For IPv4
            if let IpAddress::Ipv4(dest_ipv4) = dest {
                // Get ICMP socket
                let icmp_socket = sockets.get_mut::<smoltcp::socket::icmp::Socket>(handle);

                // Create ICMP echo request

                // Send ICMP echo request
                // The ICMP socket in smoltcp is a raw socket that gives us buffer to write into
                match icmp_socket.send(64, dest) {
                    Ok(buffer) => {
                        // Write ICMP echo request data into the buffer
                        // Simple echo request with identifier 1, sequence number 1
                        let ident_be = 1u16.to_be_bytes();
                        let seq_no_be = 1u16.to_be_bytes();
                        let data = b"abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefgh";

                        // Write ICMP header (type 8 = echo request, code 0)
                        buffer[0] = 8; // ICMP type: Echo Request
                        buffer[1] = 0; // ICMP code
                        buffer[2] = 0; // Checksum (will be filled by stack)
                        buffer[3] = 0; // Checksum (will be filled by stack)
                        buffer[4] = ident_be[0]; // Identifier high byte
                        buffer[5] = ident_be[1]; // Identifier low byte
                        buffer[6] = seq_no_be[0]; // Sequence number high byte
                        buffer[7] = seq_no_be[1]; // Sequence number low byte

                        // Write data
                        let data_len = data.len().min(buffer.len() - 8);
                        buffer[8..8 + data_len].copy_from_slice(&data[..data_len]);

                        crate::arch::console::write_line(&format!(
                            "✅ ICMP echo request prepared for {}",
                            dest
                        ));
                    }
                    Err(e) => {
                        crate::arch::console::write_line(&format!(
                            "❌ Failed to send ICMP echo request: {:?}",
                            e
                        ));
                        return Err("Failed to send ICMP echo request");
                    }
                }

                // Poll interface to process the packet (need to drop icmp_socket borrow first)
                let _ = icmp_socket;
                iface.poll(timestamp, &mut self.driver, sockets);

                // Check for echo reply
                let icmp_socket = sockets.get_mut::<smoltcp::socket::icmp::Socket>(handle);
                if icmp_socket.can_recv() {
                    match icmp_socket.recv() {
                        Ok((data, endpoint)) => {
                            crate::arch::console::write_line(&format!(
                                "✅ Received ICMP reply from {}: {} bytes",
                                endpoint,
                                data.len()
                            ));
                            return Ok(());
                        }
                        Err(_) => {
                            crate::arch::console::write_line("⚠️  No ICMP reply received");
                            return Ok(());
                        }
                    }
                } else {
                    crate::arch::console::write_line(
                        "⚠️  No ICMP reply received (socket not ready)",
                    );
                    return Ok(());
                }
            } else {
                crate::arch::console::write_line("❌ Only IPv4 ping is supported");
                return Err("Only IPv4 ping supported");
            }
        } else {
            Err("Interface not initialized")
        }
    }
}

/// Global network interfaces
static mut NETWORK_INTERFACES: Option<Vec<NetworkInterface>> = None;

/// Initialize network interfaces from PCI devices
pub fn init_interfaces(pci_devices: &[PciDevice]) -> Result<(), &'static str> {
    let mut interfaces = Vec::new();

    crate::arch::console::write_line(&format!(
        "Initializing network interfaces from {} PCI device(s)",
        pci_devices.len()
    ));

    for pci_device in pci_devices {
        match NetworkInterface::new(pci_device.clone()) {
            Ok(mut interface) => {
                if let Err(e) = interface.init() {
                    crate::arch::console::write_line(&format!(
                        "Failed to initialize interface: {}",
                        e
                    ));
                    continue;
                }
                interfaces.push(interface);
            }
            Err(e) => {
                crate::arch::console::write_line(&format!("Failed to create interface: {}", e));
            }
        }
    }

    // Always create a loopback interface
    crate::arch::console::write_line("Creating loopback interface (lo)");
    let mut loopback_interface = NetworkInterface::new_loopback();
    if let Err(e) = loopback_interface.init() {
        crate::arch::console::write_line(&format!(
            "Failed to initialize loopback interface: {}",
            e
        ));
    } else {
        interfaces.push(loopback_interface);
    }

    unsafe {
        NETWORK_INTERFACES = Some(interfaces);
    }

    crate::arch::console::write_line(&format!("Initialized {} network interface(s)", unsafe {
        NETWORK_INTERFACES.as_ref().unwrap().len()
    }));
    Ok(())
}

/// Get all network interfaces
pub fn get_interfaces() -> Option<&'static mut Vec<NetworkInterface>> {
    unsafe { NETWORK_INTERFACES.as_mut() }
}

/// Poll all network interfaces
pub fn poll_all() -> Result<(), &'static str> {
    if let Some(interfaces) = get_interfaces() {
        for interface in interfaces.iter_mut() {
            if let Err(e) = interface.poll() {
                crate::arch::console::write_line(&format!(
                    "Error polling interface {}: {}",
                    interface.name, e
                ));
            }
        }
        Ok(())
    } else {
        Err("No network interfaces")
    }
}

/// Print network interface information
pub fn print_interfaces() {
    if let Some(interfaces) = get_interfaces() {
        if interfaces.is_empty() {
            crate::arch::console::write_line("No network interfaces found");
            return;
        }

        crate::arch::console::write_line(&format!("Network Interfaces ({}):", interfaces.len()));

        for (i, interface) in interfaces.iter().enumerate() {
            crate::arch::console::write_line(&format!("  {}: {}", i, interface.name));
            crate::arch::console::write_line(&format!("    IP: {}", interface.ip_address_str()));
            crate::arch::console::write_line(&format!("    Gateway: {}", interface.gateway_str()));
            crate::arch::console::write_line(&format!("    {}", interface.stats()));
        }
    } else {
        crate::arch::console::write_line("Network subsystem not initialized");
    }
}
