#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

extern crate alloc;

use core::panic::PanicInfo;
use core::alloc::Layout;

mod allocator;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[alloc_error_handler]
fn alloc_error(_layout: Layout) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Initialize heap allocator
    allocator::init();
    
    // Test the allocator
    test_allocator();
    
    // Hang forever
    loop {}
}

fn test_allocator() {
    use alloc::vec::Vec;
    
    // Simple test: allocate a vector
    let mut vec = Vec::new();
    vec.push(1);
    vec.push(2);
    vec.push(3);
    
    // Test passes if we get here without panicking
}