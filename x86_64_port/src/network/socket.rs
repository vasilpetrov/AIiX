//! Socket API for userspace applications
//!
//! This module provides a socket API similar to POSIX sockets but simplified
//! for the AIiX kernel. It integrates with smoltcp for TCP/IP stack functionality.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};
use smoltcp::iface::SocketHandle;
// Socket types in smoltcp 0.10.0
use smoltcp::socket::tcp;
use smoltcp::socket::udp;
use smoltcp::wire::{IpAddress, IpEndpoint, Ipv4Address};

use super::interface::{get_interfaces, NetworkInterface};

/// Socket descriptor type (similar to file descriptor)
pub type SocketFd = u64;

/// Socket types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SocketType {
    Stream,   // TCP socket
    Datagram, // UDP socket
    Raw,      // Raw socket
}

/// Socket protocol
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SocketProtocol {
    Tcp,
    Udp,
    Icmp,
    Raw,
}

/// Socket option levels (simplified)
pub const SOL_SOCKET: u32 = 1;
pub const IPPROTO_TCP: u32 = 6;

/// Socket options (simplified)
pub const SO_REUSEADDR: u32 = 2;
pub const SO_KEEPALIVE: u32 = 9;
pub const SO_RCVTIMEO: u32 = 20;
pub const SO_SNDTIMEO: u32 = 21;
pub const SO_NONBLOCK: u32 = 4000; // Custom value for non-blocking mode

/// File status flags for fcntl
pub const O_NONBLOCK: i32 = 0x0004;

/// Socket address (simplified)
#[derive(Debug, Clone, Copy)]
pub struct SocketAddr {
    pub ip: IpAddress,
    pub port: u16,
}

impl SocketAddr {
    /// Create a new socket address
    pub fn new(ip: IpAddress, port: u16) -> Self {
        SocketAddr { ip, port }
    }

    /// Create from IPv4 address and port
    pub fn v4(a: u8, b: u8, c: u8, d: u8, port: u16) -> Self {
        SocketAddr {
            ip: IpAddress::v4(a, b, c, d),
            port,
        }
    }

    /// Convert to smoltcp IpEndpoint
    pub fn to_endpoint(&self) -> IpEndpoint {
        IpEndpoint {
            addr: self.ip,
            port: self.port,
        }
    }
}

/// Socket state
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SocketState {
    Unbound,
    Bound,
    Listening,
    Connected,
    Closed,
}

/// Socket structure
pub struct Socket {
    /// Socket descriptor
    pub fd: SocketFd,
    /// Socket type (TCP, UDP, etc.)
    pub socket_type: SocketType,
    /// Socket protocol
    pub protocol: SocketProtocol,
    /// Socket state
    pub state: SocketState,
    /// Local address (if bound)
    pub local_addr: Option<SocketAddr>,
    /// Remote address (if connected)
    pub remote_addr: Option<SocketAddr>,
    /// smoltcp socket handle (if created)
    pub handle: Option<SocketHandle>,
    /// Interface index (if bound to specific interface)
    pub interface_idx: Option<usize>,
    /// Receive buffer
    pub recv_buffer: Vec<u8>,
    /// Send buffer
    pub send_buffer: Vec<u8>,
    /// Socket options
    pub options: BTreeMap<(u32, u32), Vec<u8>>,
    /// Receive timeout in milliseconds (0 = no timeout)
    pub recv_timeout: u64,
    /// Send timeout in milliseconds (0 = no timeout)
    pub send_timeout: u64,
    /// Non-blocking mode
    pub non_blocking: bool,
}

impl Socket {
    /// Create a new socket
    pub fn new(fd: SocketFd, socket_type: SocketType, protocol: SocketProtocol) -> Self {
        Socket {
            fd,
            socket_type,
            protocol,
            state: SocketState::Unbound,
            local_addr: None,
            remote_addr: None,
            handle: None,
            interface_idx: None,
            recv_buffer: Vec::new(),
            send_buffer: Vec::new(),
            options: BTreeMap::new(),
            recv_timeout: 0,
            send_timeout: 0,
            non_blocking: false,
        }
    }

    /// Check if socket is ready for reading
    pub fn can_recv(&self) -> bool {
        !self.recv_buffer.is_empty()
    }

    /// Check if socket is ready for writing
    pub fn can_send(&self) -> bool {
        self.send_buffer.capacity() > self.send_buffer.len()
    }
}

/// Socket manager - manages all sockets in the system
pub struct SocketManager {
    /// Next socket descriptor
    next_fd: AtomicU64,
    /// Socket descriptors to socket objects
    sockets: BTreeMap<SocketFd, Socket>,
    /// Default interface index
    default_interface: Option<usize>,
}

impl SocketManager {
    /// Create a new socket manager
    pub fn new() -> Self {
        SocketManager {
            next_fd: AtomicU64::new(0),
            sockets: BTreeMap::new(),
            default_interface: None,
        }
    }

    /// Get the next available socket descriptor
    fn get_next_fd(&self) -> SocketFd {
        self.next_fd.fetch_add(1, Ordering::SeqCst)
    }

    /// Create a new socket
    pub fn socket(
        &mut self,
        socket_type: SocketType,
        protocol: SocketProtocol,
    ) -> Result<SocketFd, &'static str> {
        let fd = self.get_next_fd();
        let socket = Socket::new(fd, socket_type, protocol);

        self.sockets.insert(fd, socket);

        // Create corresponding smoltcp socket
        match (socket_type, protocol) {
            (SocketType::Stream, SocketProtocol::Tcp) => {
                self.create_tcp_socket(fd)?;
            }
            (SocketType::Datagram, SocketProtocol::Udp) => {
                self.create_udp_socket(fd)?;
            }
            _ => {
                // Other socket types not yet supported
                return Err("Socket type/protocol combination not supported");
            }
        }

        Ok(fd)
    }

    /// Get socket by descriptor (mutable)
    pub fn get_socket_mut(&mut self, fd: SocketFd) -> Option<&mut Socket> {
        self.sockets.get_mut(&fd)
    }

    /// Get socket by descriptor (immutable)
    pub fn get_socket(&self, fd: SocketFd) -> Option<&Socket> {
        self.sockets.get(&fd)
    }

    /// Close a socket
    pub fn close(&mut self, fd: SocketFd) -> Result<(), &'static str> {
        if let Some(mut socket) = self.sockets.remove(&fd) {
            // Update socket state
            socket.state = SocketState::Closed;

            // TODO: Clean up smoltcp socket handle if exists
            // This would require access to the network interface

            Ok(())
        } else {
            Err("Socket not found")
        }
    }

    /// Bind socket to address
    pub fn bind(&mut self, fd: SocketFd, addr: SocketAddr) -> Result<(), &'static str> {
        // Check socket state first
        {
            let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;
            if socket.state != SocketState::Unbound {
                return Err("Socket already bound or connected");
            }
        }

        // Get network interface
        let interface = self.get_default_interface()?;

        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Check if interface is initialized
        let iface = interface
            .iface
            .as_mut()
            .ok_or("Network interface not initialized")?;
        let sockets = interface
            .sockets
            .as_mut()
            .ok_or("Network interface sockets not initialized")?;

        // Get socket handle
        let handle = socket.handle.ok_or("Socket not properly initialized")?;

        // Bind based on socket type
        match socket.socket_type {
            SocketType::Stream => {
                // TCP socket - in smoltcp 0.10.0, TCP sockets are bound automatically
                // when listening or connecting
                let _tcp_socket = sockets.get_mut::<tcp::Socket>(handle);
                // TODO: Implement proper TCP bind when needed
            }
            SocketType::Datagram => {
                // UDP socket - in smoltcp 0.10.0, UDP sockets can send/receive
                // without explicit bind
                let _udp_socket = sockets.get_mut::<udp::Socket>(handle);
                // Store local address for UDP socket
            }
            _ => return Err("Unsupported socket type for bind"),
        }

        socket.local_addr = Some(addr);
        socket.state = SocketState::Bound;

        Ok(())
    }

    /// Connect socket to remote address
    pub fn connect(&mut self, fd: SocketFd, addr: SocketAddr) -> Result<(), &'static str> {
        // Check socket exists and state first
        {
            let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;
            if socket.state == SocketState::Connected {
                return Err("Socket already connected");
            }
        }

        // Get network interface
        let interface = self.get_default_interface()?;

        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        match socket.state {
            SocketState::Unbound | SocketState::Bound => {
                // Check if interface is initialized
                let iface = interface
                    .iface
                    .as_mut()
                    .ok_or("Network interface not initialized")?;
                let sockets = interface
                    .sockets
                    .as_mut()
                    .ok_or("Network interface sockets not initialized")?;

                // Get socket handle
                let handle = socket.handle.ok_or("Socket not properly initialized")?;

                // Connect based on socket type
                match socket.socket_type {
                    SocketType::Stream => {
                        // TCP socket
                        let tcp_socket = sockets.get_mut::<tcp::Socket>(handle);

                        // If not bound, bind to any address
                        if socket.local_addr.is_none() {
                            let local_addr = SocketAddr::v4(0, 0, 0, 0, 0);
                            // TODO: Implement TCP bind with smoltcp 0.10.0 API
                            socket.local_addr = Some(local_addr);
                        }

                        // Connect to remote address
                        // TODO: Implement TCP connect with smoltcp 0.10.0 API
                        // tcp_socket.connect(addr.to_endpoint(), iface.context())?;
                    }
                    SocketType::Datagram => {
                        // UDP socket - just set remote address
                        // UDP is connectionless, so we just store the address for send/recv
                    }
                    _ => return Err("Unsupported socket type for connect"),
                }

                socket.remote_addr = Some(addr);
                socket.state = SocketState::Connected;
                Ok(())
            }
            _ => Err("Socket cannot connect in current state"),
        }
    }

    /// Listen for incoming connections (TCP only)
    pub fn listen(&mut self, fd: SocketFd, backlog: usize) -> Result<(), &'static str> {
        // Check socket type and state first
        {
            let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;
            if socket.socket_type != SocketType::Stream {
                return Err("Only stream sockets can listen");
            }
            if socket.state != SocketState::Bound {
                return Err("Socket must be bound before listening");
            }
        }

        // Get network interface
        let interface = self.get_default_interface()?;

        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Check if interface is initialized
        let iface = interface
            .iface
            .as_mut()
            .ok_or("Network interface not initialized")?;
        let sockets = interface
            .sockets
            .as_mut()
            .ok_or("Network interface sockets not initialized")?;

        // Get socket handle
        let handle = socket.handle.ok_or("Socket not properly initialized")?;

        // TCP socket
        let _tcp_socket = sockets.get_mut::<tcp::Socket>(handle);

        // Start listening
        // TODO: Implement TCP listen with smoltcp 0.10.0 API
        // tcp_socket.listen()?;

        socket.state = SocketState::Listening;

        Ok(())
    }

    /// Accept incoming connection (TCP only)
    pub fn accept(&mut self, fd: SocketFd) -> Result<SocketFd, &'static str> {
        // Get network interface first
        let interface = self.get_default_interface()?;

        // Get next file descriptor before borrowing socket
        let new_fd = self.next_fd.fetch_add(1, Ordering::SeqCst);

        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Only TCP sockets can accept
        if socket.socket_type != SocketType::Stream {
            return Err("Only stream sockets can accept connections");
        }

        // Socket must be listening
        if socket.state != SocketState::Listening {
            return Err("Socket must be listening to accept connections");
        }

        // Check if interface is initialized
        let iface = interface
            .iface
            .as_mut()
            .ok_or("Network interface not initialized")?;
        let sockets = interface
            .sockets
            .as_mut()
            .ok_or("Network interface sockets not initialized")?;

        // Get socket handle
        let handle = socket.handle.ok_or("Socket not properly initialized")?;

        // Get TCP socket
        let tcp_socket = sockets.get_mut::<tcp::Socket>(handle);

        // Check if there's an incoming connection
        // In smoltcp 0.10.0, we check if the socket is active and has data
        if tcp_socket.is_active() {
            // Create new socket structure
            let mut new_socket = Socket::new(new_fd, SocketType::Stream, SocketProtocol::Tcp);
            new_socket.state = SocketState::Connected;
            new_socket.local_addr = socket.local_addr;
            new_socket.remote_addr = Some(SocketAddr::v4(0, 0, 0, 0, 0)); // Will be filled by connection

            // Add to socket map
            self.sockets.insert(new_fd, new_socket);

            // For now, just return the new socket descriptor
            // In a full implementation, we would establish the connection
            // and get the remote address

            Ok(new_fd)
        } else {
            Err("No incoming connections")
        }
    }

    /// Send data on socket
    pub fn send(&mut self, fd: SocketFd, data: &[u8]) -> Result<usize, &'static str> {
        // Check socket state first
        {
            let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;
            if socket.state != SocketState::Connected && socket.state != SocketState::Bound {
                return Err("Socket must be connected or bound to send data");
            }
        }

        // Get network interface
        let interface = self.get_default_interface()?;

        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Check if interface is initialized
        let iface = interface
            .iface
            .as_mut()
            .ok_or("Network interface not initialized")?;
        let sockets = interface
            .sockets
            .as_mut()
            .ok_or("Network interface sockets not initialized")?;

        // Get socket handle
        let handle = socket.handle.ok_or("Socket not properly initialized")?;

        // Send data based on socket type
        match socket.socket_type {
            SocketType::Stream => {
                // TCP socket
                let tcp_socket = sockets.get_mut::<tcp::Socket>(handle);

                // Check if socket is connected
                if !tcp_socket.is_open() || !tcp_socket.is_active() {
                    return Err("TCP socket not connected");
                }

                // Send data
                let result = tcp_socket.send_slice(data);
                match result {
                    Ok(len) => Ok(len),
                    Err(_) => Err("Failed to send TCP data"),
                }
            }
            SocketType::Datagram => {
                // UDP socket
                let udp_socket = sockets.get_mut::<udp::Socket>(handle);

                // Get remote endpoint for UDP
                let remote_endpoint = socket
                    .remote_addr
                    .map(|addr| addr.to_endpoint())
                    .ok_or("UDP socket not connected to remote address")?;

                // Send data
                let result = udp_socket.send_slice(data, remote_endpoint);
                match result {
                    Ok(()) => Ok(data.len()),
                    Err(_) => Err("Failed to send UDP data"),
                }
            }
            _ => Err("Unsupported socket type for send"),
        }
    }

    /// Receive data from socket
    pub fn recv(&mut self, fd: SocketFd, buf: &mut [u8]) -> Result<usize, &'static str> {
        // Get network interface first
        let interface = self.get_default_interface()?;

        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Check non-blocking mode
        if socket.non_blocking {
            // In non-blocking mode, we should return immediately if no data
            // For now, we'll still poll once but return 0 if no data
            // TODO: Implement proper non-blocking behavior
        }

        // Check if interface is initialized
        let iface = interface
            .iface
            .as_mut()
            .ok_or("Network interface not initialized")?;
        let sockets = interface
            .sockets
            .as_mut()
            .ok_or("Network interface sockets not initialized")?;

        // Get socket handle
        let handle = socket.handle.ok_or("Socket not properly initialized")?;

        // Poll the interface to process incoming packets
        let timestamp = smoltcp::time::Instant::from_millis(0);
        iface.poll(timestamp, &mut interface.driver, sockets);

        // Receive data based on socket type
        match socket.socket_type {
            SocketType::Stream => {
                // TCP socket
                let tcp_socket = sockets.get_mut::<tcp::Socket>(handle);

                // Check if data is available
                if tcp_socket.can_recv() {
                    match tcp_socket.recv_slice(buf) {
                        Ok(len) => Ok(len),
                        Err(_) => Ok(0), // No data available
                    }
                } else {
                    Ok(0) // No data available
                }
            }
            SocketType::Datagram => {
                // UDP socket
                let udp_socket = sockets.get_mut::<udp::Socket>(handle);

                // Check if data is available
                if udp_socket.can_recv() {
                    match udp_socket.recv_slice(buf) {
                        Ok((len, _endpoint)) => Ok(len),
                        Err(_) => Ok(0), // No data available
                    }
                } else {
                    Ok(0) // No data available
                }
            }
            _ => Err("Unsupported socket type for recv"),
        }
    }

    /// Get socket address
    pub fn get_addr(&self, fd: SocketFd, local: bool) -> Result<SocketAddr, &'static str> {
        let socket = self.get_socket(fd).ok_or("Socket not found")?;

        if local {
            socket.local_addr.ok_or("Socket not bound")
        } else {
            socket.remote_addr.ok_or("Socket not connected")
        }
    }

    /// Set socket options (simplified)
    pub fn set_sockopt(
        &mut self,
        fd: SocketFd,
        level: u32,
        optname: u32,
        optval: &[u8],
    ) -> Result<(), &'static str> {
        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Store the option
        socket.options.insert((level, optname), optval.to_vec());

        // Handle some common options
        match (level, optname) {
            // SOL_SOCKET = 1, SO_REUSEADDR = 2
            (SOL_SOCKET, SO_REUSEADDR) => {
                // SO_REUSEADDR - allow reuse of local addresses
                if optval.len() >= 4 {
                    // Just store it, implementation would use it during bind()
                }
            }
            // SOL_SOCKET = 1, SO_KEEPALIVE = 9
            (SOL_SOCKET, SO_KEEPALIVE) => {
                // SO_KEEPALIVE - enable keep-alive messages
                if optval.len() >= 4 {
                    // Store for TCP sockets
                }
            }
            // SOL_SOCKET = 1, SO_RCVTIMEO = 20
            (SOL_SOCKET, SO_RCVTIMEO) => {
                // SO_RCVTIMEO - receive timeout
                if optval.len() >= core::mem::size_of::<u64>() {
                    let timeout =
                        unsafe { core::ptr::read_unaligned(optval.as_ptr() as *const u64) };
                    socket.recv_timeout = timeout;
                }
            }
            // SOL_SOCKET = 1, SO_SNDTIMEO = 21
            (SOL_SOCKET, SO_SNDTIMEO) => {
                // SO_SNDTIMEO - send timeout
                if optval.len() >= core::mem::size_of::<u64>() {
                    let timeout =
                        unsafe { core::ptr::read_unaligned(optval.as_ptr() as *const u64) };
                    socket.send_timeout = timeout;
                }
            }
            // SOL_SOCKET = 1, SO_NONBLOCK = 4000 (custom)
            (SOL_SOCKET, SO_NONBLOCK) => {
                // SO_NONBLOCK - non-blocking mode
                if optval.len() >= 4 {
                    let nonblock =
                        unsafe { core::ptr::read_unaligned(optval.as_ptr() as *const i32) };
                    socket.non_blocking = nonblock != 0;
                }
            }
            // IPPROTO_TCP = 6, TCP_NODELAY = 1
            (IPPROTO_TCP, 1) => {
                // TCP_NODELAY - disable Nagle's algorithm
                if optval.len() >= 4 {
                    // Relevant for TCP sockets
                }
            }
            _ => {
                // Unknown option, just store it
            }
        }

        Ok(())
    }

    /// Get socket options (simplified)
    pub fn get_sockopt(
        &mut self,
        fd: SocketFd,
        level: u32,
        optname: u32,
        optval: &mut [u8],
    ) -> Result<(), &'static str> {
        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Get the option value
        if let Some(value) = socket.options.get(&(level, optname)) {
            if optval.len() >= value.len() {
                optval[..value.len()].copy_from_slice(value);
                Ok(())
            } else {
                Err("Buffer too small for option value")
            }
        } else {
            // Return default values for some common options
            match (level, optname) {
                // SOL_SOCKET = 1, SO_REUSEADDR = 2 (default: 0 = false)
                (SOL_SOCKET, SO_REUSEADDR) => {
                    if optval.len() >= 4 {
                        optval[0..4].copy_from_slice(&[0, 0, 0, 0]); // int = 0
                        Ok(())
                    } else {
                        Err("Buffer too small for option value")
                    }
                }
                // SOL_SOCKET = 1, SO_KEEPALIVE = 9 (default: 0 = false)
                (SOL_SOCKET, SO_KEEPALIVE) => {
                    if optval.len() >= 4 {
                        optval[0..4].copy_from_slice(&[0, 0, 0, 0]); // int = 0
                        Ok(())
                    } else {
                        Err("Buffer too small for option value")
                    }
                }
                // SOL_SOCKET = 1, SO_RCVTIMEO = 20 (default: 0 = no timeout)
                (SOL_SOCKET, SO_RCVTIMEO) => {
                    if optval.len() >= core::mem::size_of::<u64>() {
                        let timeout = socket.recv_timeout;
                        unsafe {
                            core::ptr::write_unaligned(optval.as_mut_ptr() as *mut u64, timeout);
                        }
                        Ok(())
                    } else {
                        Err("Buffer too small for option value")
                    }
                }
                // SOL_SOCKET = 1, SO_SNDTIMEO = 21 (default: 0 = no timeout)
                (SOL_SOCKET, SO_SNDTIMEO) => {
                    if optval.len() >= core::mem::size_of::<u64>() {
                        let timeout = socket.send_timeout;
                        unsafe {
                            core::ptr::write_unaligned(optval.as_mut_ptr() as *mut u64, timeout);
                        }
                        Ok(())
                    } else {
                        Err("Buffer too small for option value")
                    }
                }
                // SOL_SOCKET = 1, SO_NONBLOCK = 4000 (default: 0 = blocking)
                (SOL_SOCKET, SO_NONBLOCK) => {
                    if optval.len() >= 4 {
                        let nonblock = if socket.non_blocking { 1 } else { 0 };
                        unsafe {
                            core::ptr::write_unaligned(optval.as_mut_ptr() as *mut i32, nonblock);
                        }
                        Ok(())
                    } else {
                        Err("Buffer too small for option value")
                    }
                }
                // IPPROTO_TCP = 6, TCP_NODELAY = 1 (default: 0 = false)
                (IPPROTO_TCP, 1) => {
                    if optval.len() >= 4 {
                        optval[0..4].copy_from_slice(&[0, 0, 0, 0]); // int = 0
                        Ok(())
                    } else {
                        Err("Buffer too small for option value")
                    }
                }
                _ => Err("Option not found"),
            }
        }
    }

    /// Get the default network interface
    fn get_default_interface(&mut self) -> Result<&'static mut NetworkInterface, &'static str> {
        // Try to get network interfaces
        let interfaces = get_interfaces().ok_or("Network interfaces not initialized")?;

        if interfaces.is_empty() {
            return Err("No network interfaces available");
        }

        // Use first interface as default
        // TODO: Better interface selection logic
        Ok(&mut interfaces[0])
    }

    /// Create a TCP socket in smoltcp
    fn create_tcp_socket(&mut self, fd: SocketFd) -> Result<(), &'static str> {
        // Get network interface first
        let interface = self.get_default_interface()?;

        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Check if interface is initialized
        let iface = interface
            .iface
            .as_mut()
            .ok_or("Network interface not initialized")?;
        let sockets = interface
            .sockets
            .as_mut()
            .ok_or("Network interface sockets not initialized")?;

        // Create TCP socket buffer
        let tcp_rx_buffer = tcp::SocketBuffer::new(vec![0; 4096]);
        let tcp_tx_buffer = tcp::SocketBuffer::new(vec![0; 4096]);
        let tcp_socket = tcp::Socket::new(tcp_rx_buffer, tcp_tx_buffer);

        // Add socket to socket set
        let handle = sockets.add(tcp_socket);
        socket.handle = Some(handle);

        Ok(())
    }

    /// Create a UDP socket in smoltcp
    fn create_udp_socket(&mut self, fd: SocketFd) -> Result<(), &'static str> {
        // Get network interface first
        let interface = self.get_default_interface()?;

        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Check if interface is initialized
        let iface = interface
            .iface
            .as_mut()
            .ok_or("Network interface not initialized")?;
        let sockets = interface
            .sockets
            .as_mut()
            .ok_or("Network interface sockets not initialized")?;

        // Create UDP socket buffer
        // In smoltcp 0.10.0, PacketBuffer uses ManagedSlice
        // We need to specify the generic types explicitly
        let udp_rx_buffer =
            udp::PacketBuffer::new(vec![udp::PacketMetadata::EMPTY; 8], vec![0; 1024]);
        let udp_tx_buffer =
            udp::PacketBuffer::new(vec![udp::PacketMetadata::EMPTY; 8], vec![0; 1024]);
        let udp_socket = udp::Socket::new(udp_rx_buffer, udp_tx_buffer);

        // Add socket to socket set
        let handle = sockets.add(udp_socket);
        socket.handle = Some(handle);

        Ok(())
    }

    /// Set file descriptor flags (simplified fcntl F_SETFL)
    pub fn set_fd_flags(&mut self, fd: SocketFd, flags: i32) -> Result<(), &'static str> {
        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        // Handle O_NONBLOCK flag
        if flags & O_NONBLOCK != 0 {
            socket.non_blocking = true;
        } else {
            socket.non_blocking = false;
        }

        Ok(())
    }

    /// Get file descriptor flags (simplified fcntl F_GETFL)
    pub fn get_fd_flags(&mut self, fd: SocketFd) -> Result<i32, &'static str> {
        let socket = self.get_socket_mut(fd).ok_or("Socket not found")?;

        let mut flags = 0;
        if socket.non_blocking {
            flags |= O_NONBLOCK;
        }

        Ok(flags)
    }
}

/// Global socket manager instance
static mut SOCKET_MANAGER: Option<SocketManager> = None;

/// Initialize the socket manager
pub fn init_socket_manager() {
    unsafe {
        SOCKET_MANAGER = Some(SocketManager::new());
    }
}

/// Get mutable reference to socket manager
pub fn get_socket_manager() -> Option<&'static mut SocketManager> {
    unsafe { SOCKET_MANAGER.as_mut() }
}
