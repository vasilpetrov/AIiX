#![no_std]
#![no_main]
#![feature(panic_info_message)]
#![feature(alloc_error_handler)]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // Try to log panic if logging is initialized
    error!("Kernel panic");
    
    if let Some(location) = info.location() {
        error!(" at {}:{}:{}", location.file(), location.line(), location.column());
    }
    
    crate::arch::halt()
}

#[alloc_error_handler]
fn alloc_error(_layout: core::alloc::Layout) -> ! {
    error!("Allocation error!");
    crate::arch::halt()
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    crate::arch::early_init();
    crate::log::init();
    
    info!("=== Simple AIiX Kernel ===");
    info!("Boot successful!");
    
    // Initialize memory management
    crate::mm::init();
    
    // Run a simple test
    crate::test::run_basic_tests();
    
    info!("Kernel initialization complete");
    crate::arch::idle()
}

pub mod log;
pub mod arch;
pub mod mm;
pub mod test;