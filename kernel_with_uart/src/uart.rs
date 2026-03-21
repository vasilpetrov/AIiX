use core::ptr::{read_volatile, write_volatile};

// PL011 UART register offsets
const UART_DR: usize = 0x00;    // Data register
const UART_FR: usize = 0x18;    // Flag register
const UART_IBRD: usize = 0x24;  // Integer baud rate divisor
const UART_FBRD: usize = 0x28;  // Fractional baud rate divisor
const UART_LCRH: usize = 0x2C;  // Line control register
const UART_CR: usize = 0x30;    // Control register
const UART_IMSC: usize = 0x38;  // Interrupt mask set/clear register
const UART_ICR: usize = 0x44;   // Interrupt clear register

// Flag register bits
const FR_TXFF: u32 = 1 << 5;    // Transmit FIFO full
const FR_RXFE: u32 = 1 << 4;    // Receive FIFO empty
const FR_BUSY: u32 = 1 << 3;    // UART busy

// Line control register bits
const LCRH_FEN: u32 = 1 << 4;   // Enable FIFOs
const LCRH_WLEN_8: u32 = 3 << 5; // 8-bit word length

// Control register bits
const CR_UARTEN: u32 = 1 << 0;  // UART enable
const CR_TXE: u32 = 1 << 8;     // Transmit enable
const CR_RXE: u32 = 1 << 9;     // Receive enable

pub struct Uart {
    base_address: usize,
}

impl Uart {
    pub const unsafe fn new(base_address: usize) -> Self {
        Uart { base_address }
    }
    
    pub unsafe fn init(&self, baud_rate: u32, clock_frequency: u32) {
        let base = self.base_address;
        
        // Disable UART
        write_volatile((base + UART_CR) as *mut u32, 0);
        
        // Clear pending interrupts
        write_volatile((base + UART_ICR) as *mut u32, 0x7FF);
        
        // Set baud rate
        // Divisor = (clock_frequency / (16 * baud_rate))
        let divisor = clock_frequency / (16 * baud_rate);
        let ibrd = divisor;
        let fbrd = ((divisor - ibrd) * 64) as u32;
        
        write_volatile((base + UART_IBRD) as *mut u32, ibrd);
        write_volatile((base + UART_FBRD) as *mut u32, fbrd);
        
        // Set line control: 8-bit word length, enable FIFOs
        write_volatile((base + UART_LCRH) as *mut u32, LCRH_WLEN_8 | LCRH_FEN);
        
        // Enable UART, transmit, and receive
        write_volatile((base + UART_CR) as *mut u32, CR_UARTEN | CR_TXE | CR_RXE);
        
        // Disable interrupts
        write_volatile((base + UART_IMSC) as *mut u32, 0);
    }
    
    pub unsafe fn putc(&self, c: u8) {
        let base = self.base_address;
        
        // Wait until transmit FIFO is not full
        while read_volatile((base + UART_FR) as *const u32) & FR_TXFF != 0 {
            // Busy wait
        }
        
        // Write character to data register
        write_volatile((base + UART_DR) as *mut u32, c as u32);
    }
    
    pub unsafe fn puts(&self, s: &str) {
        for c in s.bytes() {
            self.putc(c);
        }
    }
    
    pub unsafe fn getc(&self) -> Option<u8> {
        let base = self.base_address;
        
        // Check if receive FIFO is empty
        if read_volatile((base + UART_FR) as *const u32) & FR_RXFE != 0 {
            None
        } else {
            // Read character from data register
            Some(read_volatile((base + UART_DR) as *const u32) as u8)
        }
    }
    
    pub unsafe fn is_busy(&self) -> bool {
        let base = self.base_address;
        read_volatile((base + UART_FR) as *const u32) & FR_BUSY != 0
    }
}

// Global UART instance for QEMU virt machine
// QEMU virt machine UART address: 0x09000000
pub static mut UART: Uart = unsafe { Uart::new(0x09000000) };

pub fn init() {
    unsafe {
        // Initialize UART for QEMU virt machine
        // 115200 baud, 24MHz clock (typical for QEMU virt)
        UART.init(115200, 24_000_000);
        
        // Print startup message
        UART.puts("\r\n=== AIiX Kernel with UART Support ===\r\n");
        UART.puts("UART initialized successfully\r\n");
    }
}

pub fn putc(c: u8) {
    unsafe {
        UART.putc(c);
    }
}

pub fn puts(s: &str) {
    unsafe {
        UART.puts(s);
    }
}

pub fn getc() -> Option<u8> {
    unsafe {
        UART.getc()
    }
}

// Helper function for formatted output
pub fn print(s: &str) {
    puts(s);
}

pub fn println(s: &str) {
    puts(s);
    puts("\r\n");
}