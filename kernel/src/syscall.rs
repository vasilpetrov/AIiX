use crate::proc::{self, capability};
use crate::fs::{self, FileMode};
use crate::net::socket;

#[repr(usize)]
#[derive(Debug, Clone, Copy)]
pub enum Syscall {
    Exit = 1,
    Read = 3,
    Write = 4,
    Open = 5,
    Close = 6,
    Brk = 45,
    Mmap = 90,
    Munmap = 91,
    Socket = 97,
    Bind = 98,
    Connect = 99,
    Listen = 100,
    Accept = 101,
    Send = 102,
    Recv = 103,
    SendTo = 104,
    RecvFrom = 105,
    Shutdown = 106,
    SetSockOpt = 107,
    GetSockOpt = 108,
}

#[derive(Debug)]
pub struct SyscallContext {
    pub number: usize,
    pub arg0: usize,
    pub arg1: usize,
    pub arg2: usize,
    pub arg3: usize,
    pub arg4: usize,
    pub arg5: usize,
    pub result: isize,
    pub pid: u64,
}

impl SyscallContext {
    pub fn new(number: usize, args: &[usize]) -> Self {
        Self {
            number,
            arg0: args.get(0).copied().unwrap_or(0),
            arg1: args.get(1).copied().unwrap_or(0),
            arg2: args.get(2).copied().unwrap_or(0),
            arg3: args.get(3).copied().unwrap_or(0),
            arg4: args.get(4).copied().unwrap_or(0),
            arg5: args.get(5).copied().unwrap_or(0),
            result: 0,
            pid: 0,
        }
    }
}

pub fn handle_syscall(context: &mut SyscallContext) {
    context.result = match Syscall::try_from(context.number) {
        Ok(syscall) => dispatch_syscall(syscall, context),
        Err(_) => -1,
    };
}

fn dispatch_syscall(syscall: Syscall, context: &mut SyscallContext) -> isize {
    match syscall {
        Syscall::Exit => sys_exit(context.arg0 as i32),
        Syscall::Read => sys_read(context.arg0 as i32, context.arg1 as *mut u8, context.arg2),
        Syscall::Write => sys_write(context.arg0 as i32, context.arg1 as *const u8, context.arg2),
        Syscall::Open => sys_open(context.arg0 as *const u8, context.arg1 as i32, context.arg2 as u32),
        Syscall::Close => sys_close(context.arg0 as i32),
        Syscall::Brk => sys_brk(context.arg0 as *mut u8),
        Syscall::Mmap => sys_mmap(
            context.arg0 as *mut u8,
            context.arg1,
            context.arg2 as i32,
            context.arg3 as i32,
            context.arg4 as i32,
            context.arg5 as i64,
        ) as isize,
        Syscall::Munmap => sys_munmap(context.arg0 as *mut u8, context.arg1),
        Syscall::Socket => sys_socket(context.arg0 as i32, context.arg1 as i32, context.arg2 as i32),
        Syscall::Bind => sys_bind(context.arg0 as i32, context.arg1 as *const u8, context.arg2 as u32),
        Syscall::Connect => sys_connect(context.arg0 as i32, context.arg1 as *const u8, context.arg2 as u32),
        Syscall::Listen => sys_listen(context.arg0 as i32, context.arg1 as i32),
        Syscall::Accept => sys_accept(context.arg0 as i32, context.arg1 as *mut u8, context.arg2 as *mut u32),
        Syscall::Send => sys_send(context.arg0 as i32, context.arg1 as *const u8, context.arg2, context.arg3 as i32),
        Syscall::Recv => sys_recv(context.arg0 as i32, context.arg1 as *mut u8, context.arg2, context.arg3 as i32),
        Syscall::SendTo => sys_sendto(
            context.arg0 as i32,
            context.arg1 as *const u8,
            context.arg2,
            context.arg3 as i32,
            context.arg4 as *const u8,
            context.arg5 as u32,
        ),
        Syscall::RecvFrom => sys_recvfrom(
            context.arg0 as i32,
            context.arg1 as *mut u8,
            context.arg2,
            context.arg3 as i32,
            context.arg4 as *mut u8,
            context.arg5 as *mut u32,
        ),
        Syscall::Shutdown => sys_shutdown(context.arg0 as i32, context.arg1 as i32),
        Syscall::SetSockOpt => sys_setsockopt(
            context.arg0 as i32,
            context.arg1 as i32,
            context.arg2 as i32,
            context.arg3 as *const u8,
            context.arg4 as u32,
        ),
        Syscall::GetSockOpt => sys_getsockopt(
            context.arg0 as i32,
            context.arg1 as i32,
            context.arg2 as i32,
            context.arg3 as *mut u8,
            context.arg4 as *mut u32,
        ),
    }
}

impl TryFrom<usize> for Syscall {
    type Error = ();
    
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Syscall::Exit),
            3 => Ok(Syscall::Read),
            4 => Ok(Syscall::Write),
            5 => Ok(Syscall::Open),
            6 => Ok(Syscall::Close),
            45 => Ok(Syscall::Brk),
            90 => Ok(Syscall::Mmap),
            91 => Ok(Syscall::Munmap),
            97 => Ok(Syscall::Socket),
            98 => Ok(Syscall::Bind),
            99 => Ok(Syscall::Connect),
            100 => Ok(Syscall::Listen),
            101 => Ok(Syscall::Accept),
            102 => Ok(Syscall::Send),
            103 => Ok(Syscall::Recv),
            104 => Ok(Syscall::SendTo),
            105 => Ok(Syscall::RecvFrom),
            106 => Ok(Syscall::Shutdown),
            107 => Ok(Syscall::SetSockOpt),
            108 => Ok(Syscall::GetSockOpt),
            _ => Err(()),
        }
    }
}

pub fn sys_exit(status: i32) -> isize {
    info!("Process exited with status: {}", status);
    0
}

pub fn sys_read(fd: i32, buf: *mut u8, count: usize) -> isize {
    if fd == 0 {
        capability::check_io_access(0).unwrap_or_else(|_| return -1);
        
        let slice = unsafe { core::slice::from_raw_parts_mut(buf, count) };
        let mut bytes_read = 0;
        
        for i in 0..count {
            slice[i] = 0;
            bytes_read += 1;
        }
        
        bytes_read as isize
    } else {
        -1
    }
}

pub fn sys_write(fd: i32, buf: *const u8, count: usize) -> isize {
    if fd == 1 || fd == 2 {
        capability::check_io_access(0).unwrap_or_else(|_| return -1);
        
        let slice = unsafe { core::slice::from_raw_parts(buf, count) };
        
        for &c in slice {
            crate::arch::putchar(c);
        }
        
        count as isize
    } else {
        -1
    }
}

pub fn sys_open(pathname: *const u8, flags: i32, mode: u32) -> isize {
    capability::check_filesystem_access(0).unwrap_or_else(|_| return -1);
    
    let path = unsafe {
        let mut len = 0;
        while *pathname.add(len) != 0 {
            len += 1;
        }
        core::str::from_utf8_unchecked(core::slice::from_raw_parts(pathname, len))
    };
    
    let file_mode = FileMode {
        read: flags & 0o200 != 0,
        write: flags & 0o201 != 0,
        execute: false,
    };
    
    match fs::open(path, file_mode) {
        Ok(file) => file.inode as isize,
        Err(_) => -1,
    }
}

pub fn sys_close(fd: i32) -> isize {
    0
}

pub fn sys_brk(addr: *mut u8) -> isize {
    capability::check_memory_allocation(0).unwrap_or_else(|_| return -1);
    
    if addr.is_null() {
        0
    } else {
        addr as isize
    }
}

pub fn sys_mmap(addr: *mut u8, length: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut u8 {
    capability::check_memory_allocation(0).unwrap_or_else(|_| return core::ptr::null_mut());
    
    if addr.is_null() {
        let aligned_length = (length + 4095) & !4095;
        let ptr = unsafe { core::alloc::alloc(core::alloc::Layout::from_size_align(aligned_length, 4096).unwrap()) };
        ptr
    } else {
        addr
    }
}

pub fn sys_munmap(addr: *mut u8, length: usize) -> isize {
    capability::check_memory_allocation(0).unwrap_or_else(|_| return -1);
    
    if !addr.is_null() {
        let aligned_length = (length + 4095) & !4095;
        unsafe {
            core::alloc::dealloc(addr, core::alloc::Layout::from_size_align(aligned_length, 4096).unwrap());
        }
    }
    
    0
}

pub fn sys_socket(domain: i32, socket_type: i32, protocol: i32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::create(domain, socket_type, protocol) {
        Ok(fd) => fd as isize,
        Err(_) => -1,
    }
}

pub fn sys_bind(sockfd: i32, addr: *const u8, addrlen: u32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::bind(sockfd, addr, addrlen) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn sys_connect(sockfd: i32, addr: *const u8, addrlen: u32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::connect(sockfd, addr, addrlen) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn sys_listen(sockfd: i32, backlog: i32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::listen(sockfd, backlog) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn sys_accept(sockfd: i32, addr: *mut u8, addrlen: *mut u32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::accept(sockfd, addr, addrlen) {
        Ok(fd) => fd as isize,
        Err(_) => -1,
    }
}

pub fn sys_send(sockfd: i32, buf: *const u8, len: usize, flags: i32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::send(sockfd, buf, len, flags) {
        Ok(bytes_sent) => bytes_sent as isize,
        Err(_) => -1,
    }
}

pub fn sys_recv(sockfd: i32, buf: *mut u8, len: usize, flags: i32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::recv(sockfd, buf, len, flags) {
        Ok(bytes_received) => bytes_received as isize,
        Err(_) => -1,
    }
}

pub fn sys_sendto(sockfd: i32, buf: *const u8, len: usize, flags: i32, dest_addr: *const u8, addrlen: u32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::sendto(sockfd, buf, len, flags, dest_addr, addrlen) {
        Ok(bytes_sent) => bytes_sent as isize,
        Err(_) => -1,
    }
}

pub fn sys_recvfrom(sockfd: i32, buf: *mut u8, len: usize, flags: i32, src_addr: *mut u8, addrlen: *mut u32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::recvfrom(sockfd, buf, len, flags, src_addr, addrlen) {
        Ok(bytes_received) => bytes_received as isize,
        Err(_) => -1,
    }
}

pub fn sys_shutdown(sockfd: i32, how: i32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::shutdown(sockfd, how) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn sys_setsockopt(sockfd: i32, level: i32, optname: i32, optval: *const u8, optlen: u32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::setsockopt(sockfd, level, optname, optval, optlen) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn sys_getsockopt(sockfd: i32, level: i32, optname: i32, optval: *mut u8, optlen: *mut u32) -> isize {
    capability::check_network_access(0).unwrap_or_else(|_| return -1);
    
    match socket::getsockopt(sockfd, level, optname, optval, optlen) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn init() {
    info!("System call handler initialized");
}