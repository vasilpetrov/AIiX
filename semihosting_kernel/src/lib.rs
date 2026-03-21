#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::asm;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Semihosting operations
const SYS_WRITE0: u64 = 0x04; // Write null-terminated string
const SYS_WRITEC: u64 = 0x03; // Write character

fn semihost_call(operation: u64, parameter: u64) -> u64 {
    let result: u64;
    unsafe {
        asm!(
            "hlt #0xF000",
            in("x0") operation,
            in("x1") parameter,
            lateout("x0") result,
            options(nostack, nomem)
        );
    }
    result
}

fn semihost_write_str(s: &str) {
    let ptr = s.as_ptr() as u64;
    semihost_call(SYS_WRITE0, ptr);
}

fn semihost_write_char(c: char) {
    semihost_call(SYS_WRITEC, c as u64);
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Test semihosting
    semihost_write_str("\n=== AIiX Kernel ===\n");
    semihost_write_str("Testing semihosting output\n");
    semihost_write_str("If you see this, semihosting works!\n");
    
    // Hang
    loop {}
}