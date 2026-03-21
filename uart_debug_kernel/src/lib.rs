#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::asm;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Test different UART addresses
const UART_ADDRESSES: [u64; 5] = [
    0x0900_0000, // Standard QEMU virt UART
    0x1000_0000, // Common alternative
    0x3F20_1000, // Raspberry Pi 3/4 UART
    0x1C09_0000, // Another common address
    0xFFF0_0000, // Test high address
];

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Test writing to different addresses
    for (i, &addr) in UART_ADDRESSES.iter().enumerate() {
        test_uart_address(addr, i as u8);
    }
    
    // If we get here, no address worked
    loop {}
}

fn test_uart_address(addr: u64, test_id: u8) {
    unsafe {
        // Try to write a character
        let ptr = addr as *mut u8;
        
        // Write test marker
        core::ptr::write_volatile(ptr, b'A' + test_id);
        
        // Small delay
        for _ in 0..1000 {
            asm!("nop");
        }
    }
}