#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod boot;
mod uart_pl011;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    println!("\nKERNEL PANIC!");
    loop {}
}

pub fn kernel_main() -> ! {
    // Initialize UART for serial output
    uart_pl011::init();
    
    println!("\n=== AIiX Minimal Kernel ===");
    println!("Boot successful!");
    println!("UART serial output initialized");
    
    // Test formatted output
    println!("Test number: {}", 42);
    println!("Kernel is running...");
    
    // Hang forever
    loop {}
}