#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Simple exception handler that just hangs
#[no_mangle]
pub extern "C" fn sync_exception_handler() -> ! {
    // Get exception information
    let esr: u64;
    let far: u64;
    let elr: u64;
    
    unsafe {
        asm!("mrs {}, esr_el1", out(reg) esr);
        asm!("mrs {}, far_el1", out(reg) far);
        asm!("mrs {}, elr_el1", out(reg) elr);
    }
    
    // Hang forever with exception info "encoded" in loop
    // We can't print it, but we can make the loop behavior depend on values
    let mut counter = 0;
    loop {
        counter += 1;
        
        // Different loop patterns based on exception type
        match (esr >> 26) & 0x3F {
            0x20 => { /* Instruction abort */ }
            0x24 => { /* Data abort */ }
            _ => { /* Other */ }
        }
        
        // Prevent optimization
        unsafe { asm!("nop"); }
    }
}

// Set up exception vectors
unsafe fn init_exceptions() {
    // Create a simple vector table
    let mut vectors = [0u64; 16];
    
    // All exceptions go to our handler
    let handler_addr = sync_exception_handler as *const () as u64;
    
    // For simplicity, just set VBAR
    asm!("msr vbar_el1, {}", in(reg) &vectors as *const _ as u64);
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        init_exceptions();
    }
    
    // Test 1: Try to read from invalid address (should cause data abort)
    unsafe {
        let ptr = 0xDEADBEEF as *const u32;
        let _ = ptr.read_volatile();
    }
    
    // If we get here, no exception occurred
    // Hang
    loop {}
}