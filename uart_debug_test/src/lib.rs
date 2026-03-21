#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::ptr::{read_volatile, write_volatile};

// Simple UART test - try multiple addresses
const UART_ADDRESS_QEMU: usize = 0x09000000;
const UART_ADDRESS_RPI4: usize = 0xFE201000;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Try QEMU UART address first
    test_uart(UART_ADDRESS_QEMU, "QEMU");
    
    // Try RPi4 UART address
    test_uart(UART_ADDRESS_RPI4, "RPi4");
    
    // Hang forever
    loop {}
}

fn test_uart(address: usize, name: &str) {
    unsafe {
        // Simple test: try to write a character
        // If this causes a data abort, we'll crash
        
        // Try to write to UART data register (offset 0)
        let dr_address = address as *mut u32;
        
        // Write a test character
        write_volatile(dr_address, 'X' as u32);
        
        // If we get here, the write didn't cause a data abort
        // (but the character might not actually appear)
    }
    
    // If we return from this function, the test "passed"
    // (no data abort exception)
}