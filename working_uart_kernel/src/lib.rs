#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::asm;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Simple UART write for QEMU virt machine
fn uart_write_byte(byte: u8) {
    unsafe {
        // QEMU virt machine UART at 0x09000000
        let uart_base = 0x09000000 as *mut u8;
        core::ptr::write_volatile(uart_base, byte);
    }
}

fn uart_write_str(s: &str) {
    for byte in s.bytes() {
        uart_write_byte(byte);
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Don't write to UART yet - just hang
    loop {}
}