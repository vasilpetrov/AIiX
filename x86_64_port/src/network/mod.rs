//! Network subsystem for AIiX kernel
//!
//! This module provides network stack implementation including:
//! - PCI device enumeration
//! - Network device drivers (e1000, virtio-net)
//! - TCP/IP stack integration via smoltcp
//! - Network interface management
//!
//! 🚀 AIiX 1.0.9 "Network on Steroids" Milestone 🚀
//! ================================================
//! This version introduces comprehensive network stack enhancements:
//! ✅ DNS Resolution - Hostname to IP address resolution
//! ✅ ARP Support - MAC address discovery and caching
//! ✅ ICMP/Ping Protocol - Real ICMP echo request/response
//! ✅ Socket Timeout & Non-blocking Support - Advanced socket options
//! ✅ Enhanced Network Testing - Complete test suite via 'nettest' command

#![allow(dead_code)]
#![allow(unused_variables)]

use alloc::format;

pub mod arp;
pub mod dns;
mod driver;
pub mod interface;
mod pci;
pub mod socket;

pub use interface::*;

/// Initialize the network subsystem
pub fn init() -> Result<(), &'static str> {
    crate::arch::console::write_line("Initializing network subsystem...");

    // Initialize ARP cache (MUST be before interface initialization)
    arp::init_arp_cache();
    crate::arch::console::write_line("ARP cache initialized");

    // Initialize PCI bus enumeration
    match pci::init() {
        Ok(()) => {
            // Find and initialize network devices
            let devices = pci::find_network_devices();
            if devices.is_empty() {
                crate::arch::console::write_line("No network devices found");
                // Still initialize empty interfaces
                interface::init_interfaces(&[])?;
            } else {
                crate::arch::console::write_line(&format!(
                    "Found {} network device(s)",
                    devices.len()
                ));
                // Initialize network interfaces
                interface::init_interfaces(&devices)?;
            }
        }
        Err(e) => {
            crate::arch::console::write_line(&format!("PCI init failed: {}", e));
            crate::arch::console::write_line("Continuing with empty network configuration");
            // Initialize empty interfaces
            interface::init_interfaces(&[])?;
        }
    }

    crate::arch::console::write_line("Network subsystem initialized");

    // Initialize socket manager
    socket::init_socket_manager();
    crate::arch::console::write_line("Socket manager initialized");

    // Initialize DNS resolver
    dns::init_dns_resolver();
    crate::arch::console::write_line("DNS resolver initialized");

    Ok(())
}
