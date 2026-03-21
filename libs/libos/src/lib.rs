#![no_std]
#![feature(lang_items)]

use core::panic::PanicInfo;

#[lang = "eh_personality"]
extern "C" fn eh_personality() {}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

pub mod syscall {
    pub const SYS_EXIT: usize = 1;
    pub const SYS_READ: usize = 3;
    pub const SYS_WRITE: usize = 4;
    pub const SYS_OPEN: usize = 5;
    pub const SYS_CLOSE: usize = 6;
    pub const SYS_BRK: usize = 45;
    pub const SYS_MMAP: usize = 90;
    pub const SYS_MUNMAP: usize = 91;
    pub const SYS_SOCKET: usize = 97;
    pub const SYS_BIND: usize = 98;
    pub const SYS_CONNECT: usize = 99;
    pub const SYS_LISTEN: usize = 100;
    pub const SYS_ACCEPT: usize = 101;
    pub const SYS_SEND: usize = 102;
    pub const SYS_RECV: usize = 103;
    pub const SYS_SENDTO: usize = 104;
    pub const SYS_RECVFROM: usize = 105;
    pub const SYS_SHUTDOWN: usize = 106;
    pub const SYS_SETSOCKOPT: usize = 107;
    pub const SYS_GETSOCKOPT: usize = 108;
}

#[repr(C)]
pub struct Stat {
    pub st_dev: u64,
    pub st_ino: u64,
    pub st_mode: u32,
    pub st_nlink: u32,
    pub st_uid: u32,
    pub st_gid: u32,
    pub st_rdev: u64,
    pub st_size: i64,
    pub st_blksize: i64,
    pub st_blocks: i64,
    pub st_atime: i64,
    pub st_mtime: i64,
    pub st_ctime: i64,
}

#[repr(C)]
pub struct Timeval {
    pub tv_sec: i64,
    pub tv_usec: i64,
}

#[repr(C)]
pub struct Timezone {
    pub tz_minuteswest: i32,
    pub tz_dsttime: i32,
}

#[repr(C)]
pub struct Rusage {
    pub ru_utime: Timeval,
    pub ru_stime: Timeval,
    pub ru_maxrss: i64,
    pub ru_ixrss: i64,
    pub ru_idrss: i64,
    pub ru_isrss: i64,
    pub ru_minflt: i64,
    pub ru_majflt: i64,
    pub ru_nswap: i64,
    pub ru_inblock: i64,
    pub ru_oublock: i64,
    pub ru_msgsnd: i64,
    pub ru_msgrcv: i64,
    pub ru_nsignals: i64,
    pub ru_nvcsw: i64,
    pub ru_nivcsw: i64,
}

#[repr(C)]
pub struct Dirent {
    pub d_ino: u64,
    pub d_off: i64,
    pub d_reclen: u16,
    pub d_type: u8,
    pub d_name: [u8; 256],
}

#[repr(C)]
pub struct Pollfd {
    pub fd: i32,
    pub events: i16,
    pub revents: i16,
}

pub const O_RDONLY: i32 = 0;
pub const O_WRONLY: i32 = 1;
pub const O_RDWR: i32 = 2;
pub const O_CREAT: i32 = 64;
pub const O_EXCL: i32 = 128;
pub const O_TRUNC: i32 = 512;
pub const O_APPEND: i32 = 1024;

pub const S_IFMT: u32 = 0o170000;
pub const S_IFSOCK: u32 = 0o140000;
pub const S_IFLNK: u32 = 0o120000;
pub const S_IFREG: u32 = 0o100000;
pub const S_IFBLK: u32 = 0o060000;
pub const S_IFDIR: u32 = 0o040000;
pub const S_IFCHR: u32 = 0o020000;
pub const S_IFIFO: u32 = 0o010000;

pub const S_ISUID: u32 = 0o4000;
pub const S_ISGID: u32 = 0o2000;
pub const S_ISVTX: u32 = 0o1000;

pub const S_IRWXU: u32 = 0o700;
pub const S_IRUSR: u32 = 0o400;
pub const S_IWUSR: u32 = 0o200;
pub const S_IXUSR: u32 = 0o100;

pub const S_IRWXG: u32 = 0o70;
pub const S_IRGRP: u32 = 0o40;
pub const S_IWGRP: u32 = 0o20;
pub const S_IXGRP: u32 = 0o10;

pub const S_IRWXO: u32 = 0o7;
pub const S_IROTH: u32 = 0o4;
pub const S_IWOTH: u32 = 0o2;
pub const S_IXOTH: u32 = 0o1;

pub const PROT_READ: i32 = 0x1;
pub const PROT_WRITE: i32 = 0x2;
pub const PROT_EXEC: i32 = 0x4;
pub const PROT_NONE: i32 = 0x0;

pub const MAP_SHARED: i32 = 0x01;
pub const MAP_PRIVATE: i32 = 0x02;
pub const MAP_FIXED: i32 = 0x10;
pub const MAP_ANONYMOUS: i32 = 0x20;

pub const POLLIN: i16 = 0x001;
pub const POLLPRI: i16 = 0x002;
pub const POLLOUT: i16 = 0x004;
pub const POLLERR: i16 = 0x008;
pub const POLLHUP: i16 = 0x010;
pub const POLLNVAL: i16 = 0x020;

pub const AF_UNSPEC: i32 = 0;
pub const AF_INET: i32 = 2;
pub const AF_INET6: i32 = 10;

pub const SOCK_STREAM: i32 = 1;
pub const SOCK_DGRAM: i32 = 2;
pub const SOCK_RAW: i32 = 3;

pub const IPPROTO_IP: i32 = 0;
pub const IPPROTO_TCP: i32 = 6;
pub const IPPROTO_UDP: i32 = 17;

pub const SOL_SOCKET: i32 = 1;

pub const SO_REUSEADDR: i32 = 2;
pub const SO_TYPE: i32 = 3;
pub const SO_ERROR: i32 = 4;
pub const SO_BROADCAST: i32 = 6;
pub const SO_SNDBUF: i32 = 7;
pub const SO_RCVBUF: i32 = 8;
pub const SO_KEEPALIVE: i32 = 9;
pub const SO_OOBINLINE: i32 = 10;
pub const SO_LINGER: i32 = 13;
pub const SO_RCVTIMEO: i32 = 20;
pub const SO_SNDTIMEO: i32 = 21;

pub const SHUT_RD: i32 = 0;
pub const SHUT_WR: i32 = 1;
pub const SHUT_RDWR: i32 = 2;

#[repr(C)]
pub struct Sockaddr {
    pub sa_family: u16,
    pub sa_data: [u8; 14],
}

#[repr(C)]
pub struct SockaddrIn {
    pub sin_family: u16,
    pub sin_port: u16,
    pub sin_addr: InAddr,
    pub sin_zero: [u8; 8],
}

#[repr(C)]
pub struct InAddr {
    pub s_addr: u32,
}

#[repr(C)]
pub struct SockaddrIn6 {
    pub sin6_family: u16,
    pub sin6_port: u16,
    pub sin6_flowinfo: u32,
    pub sin6_addr: In6Addr,
    pub sin6_scope_id: u32,
}

#[repr(C)]
pub struct In6Addr {
    pub s6_addr: [u8; 16],
}

#[repr(C)]
pub struct SockaddrStorage {
    pub ss_family: u16,
    pub __ss_padding: [u8; 118],
    pub __ss_align: u64,
}

#[repr(C)]
pub struct Msghdr {
    pub msg_name: *mut u8,
    pub msg_namelen: u32,
    pub msg_iov: *mut Iovec,
    pub msg_iovlen: usize,
    pub msg_control: *mut u8,
    pub msg_controllen: usize,
    pub msg_flags: i32,
}

#[repr(C)]
pub struct Iovec {
    pub iov_base: *mut u8,
    pub iov_len: usize,
}

#[repr(C)]
pub struct Cmsghdr {
    pub cmsg_len: usize,
    pub cmsg_level: i32,
    pub cmsg_type: i32,
}

pub fn syscall0(syscall: usize) -> isize {
    let ret: isize;
    unsafe {
        core::arch::asm!(
            "svc #0",
            in("x8") syscall,
            lateout("x0") ret,
            options(nostack, nomem)
        );
    }
    ret
}

pub fn syscall1(syscall: usize, arg1: usize) -> isize {
    let ret: isize;
    unsafe {
        core::arch::asm!(
            "svc #0",
            in("x8") syscall,
            in("x0") arg1,
            lateout("x0") ret,
            options(nostack, nomem)
        );
    }
    ret
}

pub fn syscall2(syscall: usize, arg1: usize, arg2: usize) -> isize {
    let ret: isize;
    unsafe {
        core::arch::asm!(
            "svc #0",
            in("x8") syscall,
            in("x0") arg1,
            in("x1") arg2,
            lateout("x0") ret,
            options(nostack, nomem)
        );
    }
    ret
}

pub fn syscall3(syscall: usize, arg1: usize, arg2: usize, arg3: usize) -> isize {
    let ret: isize;
    unsafe {
        core::arch::asm!(
            "svc #0",
            in("x8") syscall,
            in("x0") arg1,
            in("x1") arg2,
            in("x2") arg3,
            lateout("x0") ret,
            options(nostack, nomem)
        );
    }
    ret
}

pub fn syscall4(syscall: usize, arg1: usize, arg2: usize, arg3: usize, arg4: usize) -> isize {
    let ret: isize;
    unsafe {
        core::arch::asm!(
            "svc #0",
            in("x8") syscall,
            in("x0") arg1,
            in("x1") arg2,
            in("x2") arg3,
            in("x3") arg4,
            lateout("x0") ret,
            options(nostack, nomem)
        );
    }
    ret
}

pub fn syscall5(syscall: usize, arg1: usize, arg2: usize, arg3: usize, arg4: usize, arg5: usize) -> isize {
    let ret: isize;
    unsafe {
        core::arch::asm!(
            "svc #0",
            in("x8") syscall,
            in("x0") arg1,
            in("x1") arg2,
            in("x2") arg3,
            in("x3") arg4,
            in("x4") arg5,
            lateout("x0") ret,
            options(nostack, nomem)
        );
    }
    ret
}

pub fn syscall6(syscall: usize, arg1: usize, arg2: usize, arg3: usize, arg4: usize, arg5: usize, arg6: usize) -> isize {
    let ret: isize;
    unsafe {
        core::arch::asm!(
            "svc #0",
            in("x8") syscall,
            in("x0") arg1,
            in("x1") arg2,
            in("x2") arg3,
            in("x3") arg4,
            in("x4") arg5,
            in("x5") arg6,
            lateout("x0") ret,
            options(nostack, nomem)
        );
    }
    ret
}

#[no_mangle]
pub extern "C" fn _exit(status: i32) -> ! {
    syscall1(syscall::SYS_EXIT, status as usize);
    loop {}
}

#[no_mangle]
pub extern "C" fn write(fd: i32, buf: *const u8, count: usize) -> isize {
    syscall3(syscall::SYS_WRITE, fd as usize, buf as usize, count)
}

#[no_mangle]
pub extern "C" fn read(fd: i32, buf: *mut u8, count: usize) -> isize {
    syscall3(syscall::SYS_READ, fd as usize, buf as usize, count)
}

#[no_mangle]
pub extern "C" fn open(pathname: *const u8, flags: i32, mode: u32) -> isize {
    syscall3(syscall::SYS_OPEN, pathname as usize, flags as usize, mode as usize)
}

#[no_mangle]
pub extern "C" fn close(fd: i32) -> isize {
    syscall1(syscall::SYS_CLOSE, fd as usize)
}

#[no_mangle]
pub extern "C" fn brk(addr: *mut u8) -> isize {
    syscall1(syscall::SYS_BRK, addr as usize)
}

#[no_mangle]
pub extern "C" fn mmap(addr: *mut u8, length: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut u8 {
    let ret = syscall6(
        syscall::SYS_MMAP,
        addr as usize,
        length,
        prot as usize,
        flags as usize,
        fd as usize,
        offset as usize,
    );
    ret as *mut u8
}

#[no_mangle]
pub extern "C" fn munmap(addr: *mut u8, length: usize) -> isize {
    syscall2(syscall::SYS_MUNMAP, addr as usize, length)
}

#[no_mangle]
pub extern "C" fn socket(domain: i32, socket_type: i32, protocol: i32) -> isize {
    syscall3(syscall::SYS_SOCKET, domain as usize, socket_type as usize, protocol as usize)
}

#[no_mangle]
pub extern "C" fn bind(sockfd: i32, addr: *const Sockaddr, addrlen: u32) -> isize {
    syscall3(syscall::SYS_BIND, sockfd as usize, addr as usize, addrlen as usize)
}

#[no_mangle]
pub extern "C" fn connect(sockfd: i32, addr: *const Sockaddr, addrlen: u32) -> isize {
    syscall3(syscall::SYS_CONNECT, sockfd as usize, addr as usize, addrlen as usize)
}

#[no_mangle]
pub extern "C" fn listen(sockfd: i32, backlog: i32) -> isize {
    syscall2(syscall::SYS_LISTEN, sockfd as usize, backlog as usize)
}

#[no_mangle]
pub extern "C" fn accept(sockfd: i32, addr: *mut Sockaddr, addrlen: *mut u32) -> isize {
    syscall3(syscall::SYS_ACCEPT, sockfd as usize, addr as usize, addrlen as usize)
}

#[no_mangle]
pub extern "C" fn send(sockfd: i32, buf: *const u8, len: usize, flags: i32) -> isize {
    syscall4(syscall::SYS_SEND, sockfd as usize, buf as usize, len, flags as usize)
}

#[no_mangle]
pub extern "C" fn recv(sockfd: i32, buf: *mut u8, len: usize, flags: i32) -> isize {
    syscall4(syscall::SYS_RECV, sockfd as usize, buf as usize, len, flags as usize)
}

#[no_mangle]
pub extern "C" fn sendto(sockfd: i32, buf: *const u8, len: usize, flags: i32, dest_addr: *const Sockaddr, addrlen: u32) -> isize {
    syscall6(
        syscall::SYS_SENDTO,
        sockfd as usize,
        buf as usize,
        len,
        flags as usize,
        dest_addr as usize,
        addrlen as usize,
    )
}

#[no_mangle]
pub extern "C" fn recvfrom(sockfd: i32, buf: *mut u8, len: usize, flags: i32, src_addr: *mut Sockaddr, addrlen: *mut u32) -> isize {
    syscall6(
        syscall::SYS_RECVFROM,
        sockfd as usize,
        buf as usize,
        len,
        flags as usize,
        src_addr as usize,
        addrlen as usize,
    )
}

#[no_mangle]
pub extern "C" fn shutdown(sockfd: i32, how: i32) -> isize {
    syscall2(syscall::SYS_SHUTDOWN, sockfd as usize, how as usize)
}

#[no_mangle]
pub extern "C" fn setsockopt(sockfd: i32, level: i32, optname: i32, optval: *const u8, optlen: u32) -> isize {
    syscall5(
        syscall::SYS_SETSOCKOPT,
        sockfd as usize,
        level as usize,
        optname as usize,
        optval as usize,
        optlen as usize,
    )
}

#[no_mangle]
pub extern "C" fn getsockopt(sockfd: i32, level: i32, optname: i32, optval: *mut u8, optlen: *mut u32) -> isize {
    syscall5(
        syscall::SYS_GETSOCKOPT,
        sockfd as usize,
        level as usize,
        optname as usize,
        optval as usize,
        optlen as usize,
    )
}

#[no_mangle]
pub extern "C" fn putchar(c: u8) {
    write(1, &c as *const u8, 1);
}

#[no_mangle]
pub extern "C" fn getchar() -> u8 {
    let mut c = 0u8;
    let _ = read(0, &mut c as *mut u8, 1);
    c
}

pub fn print(s: &str) {
    for &c in s.as_bytes() {
        putchar(c);
    }
}

pub fn println(s: &str) {
    print(s);
    putchar(b'\n');
}

pub fn read_line(buf: &mut [u8]) -> usize {
    let mut i = 0;
    
    while i < buf.len() {
        let c = getchar();
        
        match c {
            b'\n' | b'\r' => {
                putchar(b'\n');
                break;
            }
            0x7f | 0x08 => { // Backspace/Delete
                if i > 0 {
                    i -= 1;
                    print("\x08 \x08");
                }
            }
            _ => {
                if c >= 0x20 && c < 0x7f { // Printable ASCII
                    buf[i] = c;
                    i += 1;
                    putchar(c);
                }
            }
        }
    }
    
    i
}

#[no_mangle]
pub extern "C" fn exit(status: i32) -> ! {
    _exit(status);
}