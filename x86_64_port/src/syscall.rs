use crate::arch::vga;
use crate::ipc::IPC;
use crate::scheduler::SCHEDULER;
use alloc::format;
use alloc::string::ToString;
use alloc::vec;

#[repr(u64)]
#[derive(Debug, Clone, Copy)]
pub enum SyscallNumber {
    Write = 0,
    Exit = 1,
    Fork = 2,
    GetPid = 3,
    Yield = 4,
    IpcSend = 5,
    IpcReceive = 6,
    IpcCreateQueue = 7,
    IpcDestroyQueue = 8,
    // Network syscalls (starting from 100 to avoid conflict with future standard syscalls)
    Socket = 100,
    Bind = 101,
    Connect = 102,
    Listen = 103,
    Accept = 104,
    Send = 105,
    Recv = 106,
    CloseSocket = 107,
    GetSockName = 108,
    GetPeerName = 109,
    SetSockOpt = 110,
    GetSockOpt = 111,
}

/// x86_64 Syscall Registers
/// In x86_64 Linux syscall convention:
/// rax = syscall number / return value
/// rdi = arg1, rsi = arg2, rdx = arg3, r10 = arg4, r8 = arg5, r9 = arg6
pub struct SyscallRegisters {
    pub rax: u64, // syscall number / return value
    pub rdi: u64, // arg1
    pub rsi: u64, // arg2
    pub rdx: u64, // arg3
    pub r10: u64, // arg4
    pub r8: u64,  // arg5
    pub r9: u64,  // arg6
}

impl SyscallRegisters {
    pub fn new() -> Self {
        SyscallRegisters {
            rax: 0,
            rdi: 0,
            rsi: 0,
            rdx: 0,
            r10: 0,
            r8: 0,
            r9: 0,
        }
    }

    /// Convert from x86_64 context (simplified)
    pub fn from_context(context: &[u64; 16]) -> Self {
        SyscallRegisters {
            rax: context[0],
            rdi: context[1],
            rsi: context[2],
            rdx: context[3],
            r10: context[4],
            r8: context[5],
            r9: context[6],
        }
    }

    /// Convert to x86_64 context (simplified)
    pub fn to_context(&self, context: &mut [u64; 16]) {
        context[0] = self.rax;
        context[1] = self.rdi;
        context[2] = self.rsi;
        context[3] = self.rdx;
        context[4] = self.r10;
        context[5] = self.r8;
        context[6] = self.r9;
    }
}

/// Handle a syscall (x86_64 version)
pub fn handle_syscall(regs: &mut SyscallRegisters) {
    match regs.rax {
        0 => sys_write(regs),             // write
        1 => sys_exit(regs),              // exit
        2 => sys_fork(regs),              // fork
        3 => sys_getpid(regs),            // getpid
        4 => sys_yield(regs),             // yield
        5 => sys_ipc_send(regs),          // ipc_send
        6 => sys_ipc_receive(regs),       // ipc_receive
        7 => sys_ipc_create_queue(regs),  // ipc_create_queue
        8 => sys_ipc_destroy_queue(regs), // ipc_destroy_queue
        // Network syscalls
        100 => sys_socket(regs),        // socket
        101 => sys_bind(regs),          // bind
        102 => sys_connect(regs),       // connect
        103 => sys_listen(regs),        // listen
        104 => sys_accept(regs),        // accept
        105 => sys_send(regs),          // send
        106 => sys_recv(regs),          // recv
        107 => sys_close_socket(regs),  // close_socket
        108 => sys_get_sock_name(regs), // get_sock_name
        109 => sys_get_peer_name(regs), // get_peer_name
        110 => sys_set_sock_opt(regs),  // set_sock_opt
        111 => sys_get_sock_opt(regs),  // get_sock_opt
        _ => {
            // Unknown syscall
            regs.rax = !0; // Return -1 for unknown syscall
            crate::arch::vga::print(&format!("[syscall: unknown syscall {}]", regs.rax));
        }
    }
}

/// Write syscall (uses VGA instead of UART)
fn sys_write(regs: &mut SyscallRegisters) {
    let fd = regs.rdi;
    let buf_ptr = regs.rsi as *const u8;
    let count = regs.rdx as usize;

    vga::print("[write: fd=");
    vga::print(&fd.to_string());
    vga::print(", size=");
    vga::print(&count.to_string());
    vga::print(", ptr=");
    vga::print(&format!("{:#x}", buf_ptr as u64));
    vga::println("]");

    // For now, just acknowledge the write
    // In real implementation, we would write to VGA or serial
    regs.rax = count as u64; // Return number of bytes written
}

/// Exit syscall
fn sys_exit(regs: &mut SyscallRegisters) {
    let status = regs.rdi;
    let current_pid = SCHEDULER.get_current_pid();

    vga::print("[exit: status=");
    vga::print(&status.to_string());
    vga::println("]");

    if let Some(pid) = current_pid {
        SCHEDULER.exit_process(pid, status);
    }

    // Syscall doesn't return
    regs.rax = 0;
}

/// Fork syscall (simplified)
fn sys_fork(regs: &mut SyscallRegisters) {
    vga::println("[fork]");

    // For now, return -1 (not implemented)
    regs.rax = !0;
}

/// Getpid syscall
fn sys_getpid(regs: &mut SyscallRegisters) {
    let pid = SCHEDULER.get_current_pid().unwrap_or(0);
    vga::print("[getpid: returning ");
    vga::print(&pid.to_string());
    vga::println("]");
    regs.rax = pid;
}

/// Yield syscall
fn sys_yield(regs: &mut SyscallRegisters) {
    vga::println("[yield]");

    // Get current PCB (simplified)
    let current_pid = SCHEDULER.get_current_pid();

    if let Some(_pid) = current_pid {
        // In real implementation, we would yield to scheduler
        // For now, just acknowledge
        regs.rax = 0;
    } else {
        regs.rax = !0; // No current process
    }
}

/// IPC Send syscall
fn sys_ipc_send(regs: &mut SyscallRegisters) {
    let receiver = regs.rdi;
    let msg_ptr = regs.rsi as *const u8;
    let size = regs.rdx as usize;
    let msg_type = regs.r10;

    vga::print("[ipc_send: to=");
    vga::print(&receiver.to_string());
    vga::print(", size=");
    vga::print(&size.to_string());
    vga::print(", type=");
    vga::print(&msg_type.to_string());
    vga::println("]");

    // Create a dummy message
    let mut message_data = vec![0u8; size];
    unsafe {
        core::ptr::copy_nonoverlapping(msg_ptr, message_data.as_mut_ptr(), size);
    }

    // Send message via IPC
    match IPC.send_message(receiver, &message_data, msg_type as u32) {
        Ok(_) => regs.rax = 0,   // Success
        Err(_) => regs.rax = !0, // Error
    }
}

/// IPC Receive syscall
fn sys_ipc_receive(regs: &mut SyscallRegisters) {
    let buf_ptr = regs.rdi as *mut u8;
    let buf_size = regs.rsi as usize;
    let msg_type = regs.rdx;

    vga::print("[ipc_receive: buf=");
    vga::print(&format!("{:#x}", buf_ptr as u64));
    vga::print(", size=");
    vga::print(&buf_size.to_string());
    vga::print(", type=");
    vga::print(&msg_type.to_string());
    vga::println("]");

    let current_pid = SCHEDULER.get_current_pid().unwrap_or(0);

    // Receive message via IPC
    match IPC.receive_message(current_pid, buf_ptr, buf_size, msg_type as u32) {
        Ok(size) => regs.rax = size as u64, // Return message size
        Err(_) => regs.rax = !0,            // Error or no message
    }
}

/// IPC Create Queue syscall
fn sys_ipc_create_queue(regs: &mut SyscallRegisters) {
    vga::println("[ipc_create_queue]");

    let current_pid = SCHEDULER.get_current_pid().unwrap_or(0);

    match IPC.create_queue(current_pid) {
        Ok(_) => regs.rax = 0,   // Success
        Err(_) => regs.rax = !0, // Error
    }
}

/// IPC Destroy Queue syscall
fn sys_ipc_destroy_queue(regs: &mut SyscallRegisters) {
    vga::println("[ipc_destroy_queue]");

    let current_pid = SCHEDULER.get_current_pid().unwrap_or(0);

    match IPC.remove_queue(current_pid) {
        Ok(_) => regs.rax = 0,   // Success
        Err(_) => regs.rax = !0, // Error
    }
}

// ============================================================================
// Network Syscalls
// ============================================================================

/// Socket syscall - create a new socket
fn sys_socket(regs: &mut SyscallRegisters) {
    use crate::network::socket::{get_socket_manager, SocketManager, SocketProtocol, SocketType};

    let domain = regs.rdi as u32; // Address family (e.g., AF_INET)
    let socket_type = regs.rsi as u32; // Socket type (e.g., SOCK_STREAM)
    let protocol = regs.rdx as u32; // Protocol (e.g., IPPROTO_TCP)

    crate::arch::vga::print(&format!(
        "[socket: domain={}, type={}, protocol={}]",
        domain, socket_type, protocol
    ));

    // Convert parameters to our socket types
    let socket_type = match socket_type {
        1 => SocketType::Stream,   // SOCK_STREAM
        2 => SocketType::Datagram, // SOCK_DGRAM
        3 => SocketType::Raw,      // SOCK_RAW
        _ => {
            regs.rax = !0; // Invalid socket type
            return;
        }
    };

    let protocol = match protocol {
        6 => SocketProtocol::Tcp,  // IPPROTO_TCP
        17 => SocketProtocol::Udp, // IPPROTO_UDP
        1 => SocketProtocol::Icmp, // IPPROTO_ICMP
        0 => {
            // Default protocol based on socket type
            match socket_type {
                SocketType::Stream => SocketProtocol::Tcp,
                SocketType::Datagram => SocketProtocol::Udp,
                _ => SocketProtocol::Raw,
            }
        }
        _ => {
            regs.rax = !0; // Invalid protocol
            return;
        }
    };

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Create socket
    match socket_mgr.socket(socket_type, protocol) {
        Ok(fd) => regs.rax = fd as u64,
        Err(_) => regs.rax = !0,
    }
}

/// Bind syscall - bind socket to address
fn sys_bind(regs: &mut SyscallRegisters) {
    use crate::network::socket::{get_socket_manager, SocketAddr};

    let fd = regs.rdi as u64; // Socket descriptor
    let addr_ptr = regs.rsi as *const u8; // Pointer to sockaddr structure
    let addrlen = regs.rdx as usize; // Length of address structure

    crate::arch::vga::print(&format!("[bind: fd={}, addrlen={}]", fd, addrlen));

    // For now, use a simplified address parsing
    // In a real implementation, we would parse the sockaddr structure
    let addr = if addrlen >= 16 {
        // Assume IPv4 address (struct sockaddr_in)
        unsafe {
            let addr_bytes = core::slice::from_raw_parts(addr_ptr, addrlen);
            if addr_bytes[0] == 2 && addr_bytes[1] == 0 {
                // AF_INET = 2
                let port = ((addr_bytes[2] as u16) << 8) | (addr_bytes[3] as u16);
                let ip = (addr_bytes[4], addr_bytes[5], addr_bytes[6], addr_bytes[7]);
                Some(SocketAddr::v4(ip.0, ip.1, ip.2, ip.3, port))
            } else {
                None
            }
        }
    } else {
        None
    };

    let addr = match addr {
        Some(addr) => addr,
        None => {
            regs.rax = !0; // Invalid address
            return;
        }
    };

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Bind socket
    match socket_mgr.bind(fd, addr) {
        Ok(()) => regs.rax = 0,
        Err(_) => regs.rax = !0,
    }
}

/// Connect syscall - connect socket to remote address
fn sys_connect(regs: &mut SyscallRegisters) {
    use crate::network::socket::{get_socket_manager, SocketAddr};

    let fd = regs.rdi as u64; // Socket descriptor
    let addr_ptr = regs.rsi as *const u8; // Pointer to sockaddr structure
    let addrlen = regs.rdx as usize; // Length of address structure

    crate::arch::vga::print(&format!("[connect: fd={}, addrlen={}]", fd, addrlen));

    // Simplified address parsing (same as bind)
    let addr = if addrlen >= 16 {
        unsafe {
            let addr_bytes = core::slice::from_raw_parts(addr_ptr, addrlen);
            if addr_bytes[0] == 2 && addr_bytes[1] == 0 {
                // AF_INET = 2
                let port = ((addr_bytes[2] as u16) << 8) | (addr_bytes[3] as u16);
                let ip = (addr_bytes[4], addr_bytes[5], addr_bytes[6], addr_bytes[7]);
                Some(SocketAddr::v4(ip.0, ip.1, ip.2, ip.3, port))
            } else {
                None
            }
        }
    } else {
        None
    };

    let addr = match addr {
        Some(addr) => addr,
        None => {
            regs.rax = !0; // Invalid address
            return;
        }
    };

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Connect socket
    match socket_mgr.connect(fd, addr) {
        Ok(()) => regs.rax = 0,
        Err(_) => regs.rax = !0,
    }
}

/// Listen syscall - listen for incoming connections
fn sys_listen(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor
    let backlog = regs.rsi as usize; // Maximum pending connections

    crate::arch::vga::print(&format!("[listen: fd={}, backlog={}]", fd, backlog));

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Listen on socket
    match socket_mgr.listen(fd, backlog) {
        Ok(()) => regs.rax = 0,
        Err(_) => regs.rax = !0,
    }
}

/// Accept syscall - accept incoming connection
fn sys_accept(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor
    let _addr_ptr = regs.rsi as *mut u8; // Pointer to sockaddr structure (optional)
    let _addrlen_ptr = regs.rdx as *mut u32; // Pointer to address length (optional)

    crate::arch::vga::print(&format!("[accept: fd={}]", fd));

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Accept connection
    match socket_mgr.accept(fd) {
        Ok(new_fd) => regs.rax = new_fd as u64,
        Err(_) => regs.rax = !0,
    }
}

/// Send syscall - send data on socket
fn sys_send(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor
    let buf_ptr = regs.rsi as *const u8; // Pointer to data buffer
    let len = regs.rdx as usize; // Length of data
    let _flags = regs.r10 as u32; // Flags (ignored for now)

    crate::arch::vga::print(&format!("[send: fd={}, len={}]", fd, len));

    // Get data from userspace
    let data = unsafe { core::slice::from_raw_parts(buf_ptr, len) };

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Send data
    match socket_mgr.send(fd, data) {
        Ok(bytes_sent) => regs.rax = bytes_sent as u64,
        Err(_) => regs.rax = !0,
    }
}

/// Recv syscall - receive data from socket
fn sys_recv(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor
    let buf_ptr = regs.rsi as *mut u8; // Pointer to data buffer
    let len = regs.rdx as usize; // Length of buffer
    let _flags = regs.r10 as u32; // Flags (ignored for now)

    crate::arch::vga::print(&format!("[recv: fd={}, len={}]", fd, len));

    // Get buffer from userspace
    let buf = unsafe { core::slice::from_raw_parts_mut(buf_ptr, len) };

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Receive data
    match socket_mgr.recv(fd, buf) {
        Ok(bytes_recv) => regs.rax = bytes_recv as u64,
        Err(_) => regs.rax = !0,
    }
}

/// Close socket syscall - close a socket
fn sys_close_socket(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor

    crate::arch::vga::print(&format!("[close_socket: fd={}]", fd));

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Close socket
    match socket_mgr.close(fd) {
        Ok(()) => regs.rax = 0,
        Err(_) => regs.rax = !0,
    }
}

/// Get socket name syscall - get local address of socket
fn sys_get_sock_name(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor
    let addr_ptr = regs.rsi as *mut u8; // Pointer to sockaddr structure
    let addrlen_ptr = regs.rdx as *mut u32; // Pointer to address length

    crate::arch::vga::print(&format!("[get_sock_name: fd={}]", fd));

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Get socket address
    match socket_mgr.get_addr(fd, true) {
        Ok(addr) => {
            // Fill sockaddr_in structure
            unsafe {
                if !addrlen_ptr.is_null() {
                    *addrlen_ptr = 16; // sizeof(struct sockaddr_in)
                }

                if !addr_ptr.is_null() {
                    let addr_bytes = core::slice::from_raw_parts_mut(addr_ptr, 16);
                    // AF_INET = 2
                    addr_bytes[0] = 2;
                    addr_bytes[1] = 0;
                    // Port (network byte order)
                    addr_bytes[2] = (addr.port >> 8) as u8;
                    addr_bytes[3] = addr.port as u8;
                    // IP address
                    if let smoltcp::wire::IpAddress::Ipv4(ipv4) = addr.ip {
                        let ip_bytes = ipv4.as_bytes();
                        addr_bytes[4] = ip_bytes[0];
                        addr_bytes[5] = ip_bytes[1];
                        addr_bytes[6] = ip_bytes[2];
                        addr_bytes[7] = ip_bytes[3];
                    }
                    // Rest zero
                    for i in 8..16 {
                        addr_bytes[i] = 0;
                    }
                }
            }
            regs.rax = 0;
        }
        Err(_) => regs.rax = !0,
    }
}

/// Get peer name syscall - get remote address of socket
fn sys_get_peer_name(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor
    let addr_ptr = regs.rsi as *mut u8; // Pointer to sockaddr structure
    let addrlen_ptr = regs.rdx as *mut u32; // Pointer to address length

    crate::arch::vga::print(&format!("[get_peer_name: fd={}]", fd));

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Get socket address
    match socket_mgr.get_addr(fd, false) {
        Ok(addr) => {
            // Fill sockaddr_in structure (same as get_sock_name)
            unsafe {
                if !addrlen_ptr.is_null() {
                    *addrlen_ptr = 16; // sizeof(struct sockaddr_in)
                }

                if !addr_ptr.is_null() {
                    let addr_bytes = core::slice::from_raw_parts_mut(addr_ptr, 16);
                    // AF_INET = 2
                    addr_bytes[0] = 2;
                    addr_bytes[1] = 0;
                    // Port (network byte order)
                    addr_bytes[2] = (addr.port >> 8) as u8;
                    addr_bytes[3] = addr.port as u8;
                    // IP address
                    if let smoltcp::wire::IpAddress::Ipv4(ipv4) = addr.ip {
                        let ip_bytes = ipv4.as_bytes();
                        addr_bytes[4] = ip_bytes[0];
                        addr_bytes[5] = ip_bytes[1];
                        addr_bytes[6] = ip_bytes[2];
                        addr_bytes[7] = ip_bytes[3];
                    }
                    // Rest zero
                    for i in 8..16 {
                        addr_bytes[i] = 0;
                    }
                }
            }
            regs.rax = 0;
        }
        Err(_) => regs.rax = !0,
    }
}

/// Set socket option syscall
fn sys_set_sock_opt(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor
    let level = regs.rsi as u32; // Option level (e.g., SOL_SOCKET)
    let optname = regs.rdx as u32; // Option name
    let optval_ptr = regs.r10 as *const u8; // Pointer to option value
    let optlen = regs.r8 as usize; // Length of option value

    crate::arch::vga::print(&format!(
        "[set_sock_opt: fd={}, level={}, optname={}, optlen={}]",
        fd, level, optname, optlen
    ));

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Read option value from userspace
    let optval = unsafe {
        if optlen > 0 && !optval_ptr.is_null() {
            core::slice::from_raw_parts(optval_ptr, optlen)
        } else {
            &[]
        }
    };

    // Set socket option
    match socket_mgr.set_sockopt(fd, level, optname, optval) {
        Ok(()) => regs.rax = 0,
        Err(_) => regs.rax = !0,
    }
}

/// Get socket option syscall
fn sys_get_sock_opt(regs: &mut SyscallRegisters) {
    use crate::network::socket::get_socket_manager;

    let fd = regs.rdi as u64; // Socket descriptor
    let level = regs.rsi as u32; // Option level (e.g., SOL_SOCKET)
    let optname = regs.rdx as u32; // Option name
    let optval_ptr = regs.r10 as *mut u8; // Pointer to option value buffer
    let optlen_ptr = regs.r8 as *mut u32; // Pointer to option length

    crate::arch::vga::print(&format!(
        "[get_sock_opt: fd={}, level={}, optname={}]",
        fd, level, optname
    ));

    // Get socket manager
    let socket_mgr = get_socket_manager()
        .ok_or("Socket manager not initialized")
        .unwrap();

    // Get current option length if provided
    let mut optlen = if !optlen_ptr.is_null() {
        unsafe { *optlen_ptr as usize }
    } else {
        0
    };

    // Prepare buffer for option value
    let mut optval = vec![0u8; optlen];

    // Get socket option
    match socket_mgr.get_sockopt(fd, level, optname, &mut optval) {
        Ok(()) => {
            // Copy value back to userspace if buffer provided
            if optlen > 0 && !optval_ptr.is_null() {
                unsafe {
                    core::ptr::copy_nonoverlapping(optval.as_ptr(), optval_ptr, optlen);
                }
            }

            // Update option length if pointer provided
            if !optlen_ptr.is_null() {
                unsafe {
                    *optlen_ptr = optlen as u32;
                }
            }

            regs.rax = 0;
        }
        Err(_) => regs.rax = !0,
    }
}

/// x86_64 syscall entry
pub unsafe fn syscall_entry() -> ! {
    // In x86_64, syscall enters via syscall instruction
    // This would save registers and call handle_syscall
    // For now, just hang
    loop {}
}
