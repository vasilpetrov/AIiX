//! DNS resolver for hostname to IP address resolution
//!
//! This module provides DNS resolution functionality.
//! Currently implements a simple hostname-to-IP mapping for common hosts.
//! TODO: Implement full DNS resolution using smoltcp's DNS socket.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use smoltcp::wire::IpAddress;

/// DNS resolver errors
#[derive(Debug)]
pub enum DnsError {
    /// Hostname not found in local cache
    HostNotFound,
    /// Invalid hostname
    InvalidHostname,
}

/// DNS resolver instance
pub struct DnsResolver {
    /// Local hostname-to-IP mapping
    host_cache: Vec<(&'static str, IpAddress)>,
}

impl DnsResolver {
    /// Create a new DNS resolver with default mappings
    pub fn new() -> Self {
        // Default hostname mappings for common hosts
        let host_cache = vec![
            ("localhost", IpAddress::v4(127, 0, 0, 1)),
            ("example.com", IpAddress::v4(93, 184, 216, 34)),
            ("google.com", IpAddress::v4(142, 250, 185, 206)),
            ("cloudflare.com", IpAddress::v4(104, 16, 132, 229)),
        ];

        DnsResolver { host_cache }
    }

    /// Resolve a hostname to IP addresses
    pub fn resolve(&self, hostname: &str) -> Result<Vec<IpAddress>, DnsError> {
        // Validate hostname
        if hostname.is_empty() || hostname.len() > 253 {
            return Err(DnsError::InvalidHostname);
        }

        // Look up in cache
        for (cached_host, ip) in &self.host_cache {
            if hostname.eq_ignore_ascii_case(cached_host) {
                return Ok(vec![*ip]);
            }
        }

        Err(DnsError::HostNotFound)
    }

    /// Resolve a hostname to the first IP address found
    pub fn resolve_first(&self, hostname: &str) -> Result<IpAddress, DnsError> {
        let addresses = self.resolve(hostname)?;
        addresses.first().copied().ok_or(DnsError::HostNotFound)
    }

    /// Perform reverse DNS lookup (IP to hostname)
    pub fn reverse_lookup(&self, ip: IpAddress) -> Result<String, DnsError> {
        // Look up in cache
        for (cached_host, cached_ip) in &self.host_cache {
            if *cached_ip == ip {
                return Ok((*cached_host).to_string());
            }
        }

        Err(DnsError::HostNotFound)
    }

    /// Add a hostname-to-IP mapping
    pub fn add_mapping(&mut self, hostname: &'static str, ip: IpAddress) {
        self.host_cache.push((hostname, ip));
    }
}

/// Global DNS resolver instance
static mut DNS_RESOLVER: Option<DnsResolver> = None;

/// Initialize the DNS resolver
pub fn init_dns_resolver() {
    unsafe {
        DNS_RESOLVER = Some(DnsResolver::new());
    }
}

/// Get the DNS resolver instance
pub fn get_dns_resolver() -> Option<&'static mut DnsResolver> {
    unsafe { DNS_RESOLVER.as_mut() }
}

/// Resolve a hostname using the global DNS resolver
pub fn resolve_hostname(hostname: &str) -> Result<Vec<IpAddress>, DnsError> {
    get_dns_resolver()
        .ok_or(DnsError::HostNotFound)?
        .resolve(hostname)
}

/// Resolve a hostname to the first IP address using the global DNS resolver
pub fn resolve_hostname_first(hostname: &str) -> Result<IpAddress, DnsError> {
    get_dns_resolver()
        .ok_or(DnsError::HostNotFound)?
        .resolve_first(hostname)
}
