#![no_std]
#![no_main]

use libos::{println, exit};

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("AIiX Init Process v0.1.0");
    println!("Starting system initialization...");
    
    println!("1. Mounting filesystems...");
    println!("2. Starting device drivers...");
    println!("3. Launching shell...");
    
    println!("System initialization complete!");
    
    exit(0);
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("Init panic: {}", info);
    exit(1);
}