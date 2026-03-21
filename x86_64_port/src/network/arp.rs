//! ARP (Address Resolution Protocol) support
//!
//! This module provides ARP functionality for mapping IP addresses to MAC addresses.
//! ARP is essential for local network communication.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use smoltcp::wire::{EthernetAddress, IpAddress};

/// ARP cache entry
#[derive(Debug, Clone)]
pub struct ArpEntry {
    /// IP address
    pub ip: IpAddress,
    /// MAC address
    pub mac: EthernetAddress,
    /// Entry age (in some time unit)
    pub age: u64,
}

/// ARP cache errors
#[derive(Debug)]
pub enum ArpError {
    /// Entry not found in cache
    EntryNotFound,
    /// Invalid IP address
    InvalidIp,
    /// ARP request failed
    RequestFailed,
}

/// ARP cache structure
pub struct ArpCache {
    /// Cache entries
    entries: Vec<ArpEntry>,
    /// Maximum cache size
    max_size: usize,
}

impl ArpCache {
    /// Create a new ARP cache
    pub fn new(max_size: usize) -> Self {
        ArpCache {
            entries: Vec::with_capacity(max_size),
            max_size,
        }
    }

    /// Look up an IP address in the ARP cache
    pub fn lookup(&self, ip: IpAddress) -> Option<EthernetAddress> {
        for entry in &self.entries {
            if entry.ip == ip {
                return Some(entry.mac);
            }
        }
        None
    }

    /// Add or update an entry in the ARP cache
    pub fn insert(&mut self, ip: IpAddress, mac: EthernetAddress) {
        // Check if entry already exists
        for entry in &mut self.entries {
            if entry.ip == ip {
                entry.mac = mac;
                entry.age = 0;
                return;
            }
        }

        // Add new entry
        if self.entries.len() >= self.max_size {
            // Remove oldest entry (simplified LRU)
            self.entries.remove(0);
        }

        self.entries.push(ArpEntry { ip, mac, age: 0 });
    }

    /// Remove an entry from the ARP cache
    pub fn remove(&mut self, ip: IpAddress) -> Result<(), ArpError> {
        let pos = self.entries.iter().position(|e| e.ip == ip);
        if let Some(pos) = pos {
            self.entries.remove(pos);
            Ok(())
        } else {
            Err(ArpError::EntryNotFound)
        }
    }

    /// Clear the ARP cache
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Get all entries in the cache
    pub fn entries(&self) -> &[ArpEntry] {
        &self.entries
    }

    /// Get the maximum cache size
    pub fn max_size(&self) -> usize {
        self.max_size
    }

    /// Age entries (simplified aging mechanism)
    pub fn age_entries(&mut self) {
        for entry in &mut self.entries {
            entry.age = entry.age.saturating_add(1);
        }

        // Remove entries that are too old (age > 100)
        self.entries.retain(|e| e.age <= 100);
    }
}

/// Global ARP cache instance
static mut ARP_CACHE: Option<ArpCache> = None;

/// Initialize the ARP cache
pub fn init_arp_cache() {
    unsafe {
        ARP_CACHE = Some(ArpCache::new(100)); // Default cache size: 100 entries
    }
}

/// Get the ARP cache instance
pub fn get_arp_cache() -> Option<&'static mut ArpCache> {
    unsafe { ARP_CACHE.as_mut() }
}

/// Look up an IP address in the global ARP cache
pub fn arp_lookup(ip: IpAddress) -> Option<EthernetAddress> {
    get_arp_cache().and_then(|cache| cache.lookup(ip))
}

/// Add an entry to the global ARP cache
pub fn arp_insert(ip: IpAddress, mac: EthernetAddress) {
    if let Some(cache) = get_arp_cache() {
        cache.insert(ip, mac);
    }
}

/// Show ARP cache contents (for debugging)
pub fn show_arp_cache() -> String {
    if let Some(cache) = get_arp_cache() {
        let mut result = String::new();
        result.push_str("ARP Cache:\n");
        result.push_str("IP Address        MAC Address        Age\n");
        result.push_str("----------------------------------------\n");

        for entry in cache.entries() {
            let ip_str = match entry.ip {
                smoltcp::wire::IpAddress::Ipv4(ipv4) => {
                    let bytes = ipv4.as_bytes();
                    format!("{}.{}.{}.{}", bytes[0], bytes[1], bytes[2], bytes[3])
                }
                _ => "Unknown".to_string(),
            };

            let mac_str = format!(
                "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                entry.mac.0[0],
                entry.mac.0[1],
                entry.mac.0[2],
                entry.mac.0[3],
                entry.mac.0[4],
                entry.mac.0[5]
            );

            result.push_str(&format!("{:16} {:18} {}\n", ip_str, mac_str, entry.age));
        }

        result
    } else {
        "ARP cache not initialized".to_string()
    }
}
