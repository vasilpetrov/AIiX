#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::asm;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Exception vector table
#[link_section = ".text.exceptions"]
#[no_mangle]
pub static EXCEPTION_VECTORS: [u32; 32] = [
    // Current EL with SP0
    0xd503201f, // nop (sync)
    0xd503201f, // nop (irq)
    0xd503201f, // nop (fiq)
    0xd503201f, // nop (serror)
    
    // Current EL with SPx
    0xd503201f, // nop (sync)
    0xd503201f, // nop (irq)
    0xd503201f, // nop (fiq)
    0xd503201f, // nop (serror)
    
    // Lower EL using AArch64
    0xd503201f, // nop (sync)
    0xd503201f, // nop (irq)
    0xd503201f, // nop (fiq)
    0xd503201f, // nop (serror)
    
    // Lower EL using AArch32
    0xd503201f, // nop (sync)
    0xd503201f, // nop (irq)
    0xd503201f, // nop (fiq)
    0xd503201f, // nop (serror)
];

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Set exception vector base address
    unsafe {
        asm!("msr vbar_el1, {}", in(reg) &EXCEPTION_VECTORS as *const u32 as u64);
        asm!("isb");
    }
    
    // Now try UART write
    test_uart();
    
    loop {}
}

fn test_uart() {
    let uart_addr = 0x0900_0000 as *mut u8;
    
    unsafe {
        // Try to write
        core::ptr::write_volatile(uart_addr, b'X');
    }
}