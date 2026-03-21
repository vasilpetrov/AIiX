#![no_std]
#![no_main]
#![feature(asm_const)]
#![feature(naked_functions)]
#![feature(panic_info_message)]
#![feature(alloc_error_handler)]

#[macro_use]
extern crate log;
extern crate alloc;

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use alloc::string::String;

pub mod arch;
pub mod mm;
pub mod proc;
pub mod ipc;
pub mod sync;
pub mod driver;
pub mod fs;
pub mod net;
pub mod gfx;
pub mod storage;
pub mod syscall;
pub mod elf;
mod kernel_log;
mod test;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    error!("Kernel panic: {}", info);
    
    if let Some(location) = info.location() {
        error!(" at {}:{}:{}", location.file(), location.line(), location.column());
    }
    
    if let Some(message) = info.message() {
        error!("Message: {}", message);
    }
    
    arch::halt()
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    arch::early_init();
    crate::kernel_log::init();
    mm::init();
    proc::init();
    driver::init();
    driver::manager::init();
    fs::init();
    fs::vfs::init();
    net::init();
    net::socket::init();
    net::tcp::init();
    gfx::init();
    storage::init();
    syscall::init();
    elf::init();
    
    test_system();
    
    info!("Microkernel initialized");
    
    arch::idle()
}

fn test_system() {
    info!("=== System Test ===");
    
    info!("Memory: {} free frames", crate::mm::frame::available_frames());
    
    if let Some(pid) = crate::proc::create_process(crate::proc::Capability::minimal()) {
        info!("Created test process with PID {}", pid);
    }
    
    let mode = crate::fs::FileMode {
        read: true,
        write: false,
        execute: false,
    };
    
    if let Ok(file) = crate::fs::open("/test.txt", mode) {
        info!("Opened test file with inode {}", file.inode);
    }
    
    test::test_syscalls();
    
    test_network();
    test_graphics();
    test_storage();
    
    info!("=== Test Complete ===");
}

fn test_network() {
    info!("Testing network stack...");
    
    let socket_type = crate::net::socket::SocketType::Stream;
    let protocol = crate::net::socket::SocketProtocol::Tcp;
    
    if let Ok(socket_id) = crate::net::socket::create_socket(socket_type, protocol) {
        info!("Created TCP socket with ID {}", socket_id);
        
        let local_ip = [192, 168, 1, 100];
        let local_port = 8080;
        
        if crate::net::socket::bind_socket(socket_id, local_ip, local_port).is_ok() {
            info!("Bound socket to {}:{}", 
                  crate::net::ip::ip_to_string(&local_ip), local_port);
        }
    }
}

fn test_graphics() {
    info!("Testing graphics subsystem...");
    // Graphics test temporarily disabled
    info!("Graphics test skipped");
}

fn test_storage() {
    info!("Testing storage subsystem...");
    // Storage test temporarily disabled
    info!("Storage test skipped");
}