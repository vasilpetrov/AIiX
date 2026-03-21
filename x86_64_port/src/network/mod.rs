//! Network subsystem for AIiX kernel
//!
//! This module provides network stack implementation including:
//! - PCI device enumeration
//! - Network device drivers (e1000, virtio-net)
//! - TCP/IP stack integration via smoltcp
//! - Network interface management

#![allow(dead_code)]
#![allow(unused_variables)]

use alloc::format;

mod driver;
pub mod interface;
mod pci;

pub use interface::*;

/// Initialize the network subsystem
pub fn init() -> Result<(), &'static str> {
    crate::arch::console::write_line("Initializing network subsystem...");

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
    Ok(())
}

/// Test function to verify loopback interface works
#[cfg(test)]
pub fn test_loopback_interface() -> Result<(), &'static str> {
    use crate::arch::console;

    console::write_line("Testing loopback interface...");

    // Initialize network
    init()?;

    // Get interfaces
    if let Some(interfaces) = interface::get_interfaces() {
        console::write_line(&format!("Found {} interface(s)", interfaces.len()));

        let mut found_loopback = false;
        for interface in interfaces {
            console::write_line(&format!("  Interface: {}", interface.name));
            console::write_line(&format!("    IP: {}", interface.ip_address_str()));

            if interface.name == "lo" {
                found_loopback = true;
                console::write_line("    ✓ Loopback interface found!");

                // Check IP address
                if interface.ip_address_str().contains("127.0.0.1") {
                    console::write_line("    ✓ Loopback IP address correct (127.0.0.1)");
                } else {
                    console::write_line("    ✗ Loopback IP address incorrect");
                    return Err("Loopback IP address incorrect");
                }
            }
        }

        if !found_loopback {
            console::write_line("✗ No loopback interface found");
            return Err("No loopback interface found");
        }

        console::write_line("✓ Loopback interface test passed");
        Ok(())
    } else {
        console::write_line("✗ No network interfaces found");
        Err("No network interfaces found")
    }
}
