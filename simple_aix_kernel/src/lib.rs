#![no_std]
#![no_main]
#![feature(panic_info_message)]
#![feature(alloc_error_handler)]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    loop {}
}

#[alloc_error_handler]
fn alloc_error(_layout: core::alloc::Layout) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Simple boot message
    loop {}
}

pub mod arch {
    pub mod aarch64 {
        pub fn early_init() {
            // Do nothing for now
        }
        
        pub fn halt() -> ! {
            loop {}
        }
    }
}