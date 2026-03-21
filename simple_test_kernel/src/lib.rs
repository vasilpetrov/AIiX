#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::asm;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Test 1: Can we execute simple instructions?
    unsafe {
        asm!("mov x0, #42");
        asm!("mov x1, #100");
        asm!("add x2, x0, x1"); // x2 should be 142
    }
    
    // Test 2: Try to read from a known memory location
    // (kernel code itself should be readable)
    let kernel_code_ptr = _start as *const u8;
    let first_byte = unsafe { core::ptr::read(kernel_code_ptr) };
    
    // Test 3: Try to write to stack (should work)
    let mut stack_var: u32 = 0xDEADBEEF;
    stack_var = 0xCAFEBABE;
    
    // If we get here, basic CPU and memory access works
    // Hang
    loop {}
}