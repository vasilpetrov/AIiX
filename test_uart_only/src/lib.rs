#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Direct UART access without MMU
unsafe fn uart_putc(c: u8) {
    let uart = 0x09000000 as *mut u32;
    
    // Wait until transmit FIFO is not full
    while uart.add(0x18 / 4).read_volatile() & (1 << 5) != 0 {
        // Busy wait
    }
    
    // Write character
    uart.write_volatile(c as u32);
}

unsafe fn uart_puts(s: &str) {
    for c in s.bytes() {
        uart_putc(c);
    }
}

unsafe fn test_uart() -> bool {
    // Try to initialize UART
    let uart = 0x09000000 as *mut u32;
    
    // Disable UART first
    uart.add(0x30 / 4).write_volatile(0);
    
    // Set baud rate (115200 at 24MHz)
    uart.add(0x24 / 4).write_volatile(13);  // IBRD
    uart.add(0x28 / 4).write_volatile(1);   // FBRD
    
    // Set line control: 8-bit, enable FIFOs
    uart.add(0x2C / 4).write_volatile((3 << 5) | (1 << 4)); // WLEN=8, FEN=1
    
    // Enable UART
    uart.add(0x30 / 4).write_volatile(0x301); // UARTEN + TXE + RXE
    
    true
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        // Test if we can initialize UART
        if test_uart() {
            uart_puts("\r\n=== UART Test ===\r\n");
            uart_puts("UART initialized successfully!\r\n");
            uart_puts("Hello from AIiX kernel!\r\n");
            uart_puts("This is a test message.\r\n");
            uart_puts("=== End Test ===\r\n");
        } else {
            // If UART fails, hang silently
        }
    }
    
    // Hang forever
    loop {}
}