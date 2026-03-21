#![no_std]
#![no_main]

use libos::{println, exit};
use libc::{mmap, munmap, PROT_READ, PROT_WRITE, MAP_SHARED, MAP_ANONYMOUS};

// Raspberry Pi 4 PL011 UART constants
const PL011_UART_BASE: usize = 0xFE20_1000; // MMIO_BASE + UART_OFFSET
const PAGE_SIZE: usize = 4096;

// PL011 UART register offsets
const DR: usize = 0x00;    // Data Register
const FR: usize = 0x18;    // Flag Register
const IBRD: usize = 0x24;  // Integer Baud Rate Divisor
const FBRD: usize = 0x28;  // Fractional Baud Rate Divisor
const LCR_H: usize = 0x2C; // Line Control Register
const CR: usize = 0x30;    // Control Register
const IMSC: usize = 0x38;  // Interrupt Mask Set/Clear Register
const RIS: usize = 0x3C;   // Raw Interrupt Status Register
const MIS: usize = 0x40;   // Masked Interrupt Status Register
const ICR: usize = 0x44;   // Interrupt Clear Register

// Flag register bits
const FR_TXFF: u32 = 1 << 5; // Transmit FIFO full
const FR_TXFE: u32 = 1 << 7; // Transmit FIFO empty
const FR_RXFE: u32 = 1 << 4; // Receive FIFO empty

// Control register bits
const CR_UARTEN: u32 = 1 << 0; // UART enable
const CR_TXE: u32 = 1 << 8;    // Transmit enable
const CR_RXE: u32 = 1 << 9;    // Receive enable

// Line control register bits
const LCR_H_WLEN_8: u32 = 0b11 << 5; // Word length: 8 bits
const LCR_H_FEN: u32 = 1 << 4;       // FIFO enable

struct Pl011Uart {
    base: *mut u32,
}

impl Pl011Uart {
    unsafe fn new() -> Option<Self> {
        // Map PL011 UART MMIO region
        let base = mmap(
            PL011_UART_BASE as *mut u8,
            PAGE_SIZE,
            PROT_READ | PROT_WRITE,
            MAP_SHARED | MAP_ANONYMOUS,
            -1,
            0,
        ) as *mut u32;
        
        if base.is_null() {
            return None;
        }
        
        Some(Self { base })
    }
    
    fn init(&mut self, baud_rate: u32) {
        unsafe {
            // Disable UART
            self.base.add(CR / 4).write_volatile(0x00);
            
            // Clear pending interrupts
            self.base.add(ICR / 4).write_volatile(0x7FF);
            
            // Set baud rate (default: 115200)
            // UART clock = 48MHz
            let divisor = 48_000_000 / (16 * baud_rate);
            let ibrd = divisor;
            let fbrd = ((divisor - ibrd as u32) * 64) as u32;
            
            self.base.add(IBRD / 4).write_volatile(ibrd);
            self.base.add(FBRD / 4).write_volatile(fbrd);
            
            // Set line control: 8 bits, no parity, FIFO enabled
            self.base.add(LCR_H / 4).write_volatile(LCR_H_WLEN_8 | LCR_H_FEN);
            
            // Enable UART, TX, RX
            self.base.add(CR / 4).write_volatile(CR_UARTEN | CR_TXE | CR_RXE);
        }
    }
    
    fn is_write_ready(&self) -> bool {
        unsafe {
            self.base.add(FR / 4).read_volatile() & FR_TXFF == 0
        }
    }
    
    fn is_read_ready(&self) -> bool {
        unsafe {
            self.base.add(FR / 4).read_volatile() & FR_RXFE == 0
        }
    }
    
    fn write_byte(&mut self, byte: u8) {
        while !self.is_write_ready() {}
        unsafe {
            self.base.add(DR / 4).write_volatile(byte as u32);
        }
    }
    
    fn read_byte(&mut self) -> Option<u8> {
        if self.is_read_ready() {
            unsafe {
                Some(self.base.add(DR / 4).read_volatile() as u8)
            }
        } else {
            None
        }
    }
    
    fn write_str(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }
    
    fn enable_interrupts(&mut self) {
        unsafe {
            // Enable receive interrupt
            self.base.add(IMSC / 4).write_volatile(0x10); // RXIM
        }
    }
    
    fn disable_interrupts(&mut self) {
        unsafe {
            self.base.add(IMSC / 4).write_volatile(0x00);
        }
    }
    
    fn clear_interrupts(&mut self) {
        unsafe {
            self.base.add(ICR / 4).write_volatile(0x7FF);
        }
    }
}

fn handle_command(driver: &mut Pl011Uart, command: u64, arg1: u64, arg2: u64) -> (u64, [u64; 4]) {
    match command {
        0 => { // INIT
            let baud_rate = if arg1 == 0 { 115200 } else { arg1 as u32 };
            driver.init(baud_rate);
            (0, [0; 4])
        }
        1 => { // WRITE
            let buf = arg2 as *const u8;
            let len = arg1 as usize;
            
            for i in 0..len {
                let byte = unsafe { *buf.add(i) };
                driver.write_byte(byte);
            }
            
            (len as u64, [0; 4])
        }
        2 => { // READ
            let buf = arg2 as *mut u8;
            let len = arg1 as usize;
            let mut bytes_read = 0;
            
            for i in 0..len {
                if let Some(byte) = driver.read_byte() {
                    unsafe { *buf.add(i) = byte; }
                    bytes_read += 1;
                } else {
                    break;
                }
            }
            
            (bytes_read as u64, [0; 4])
        }
        3 => { // WRITE_STRING
            let s_ptr = arg1 as *const u8;
            let mut len = 0;
            
            // Find string length
            unsafe {
                while *s_ptr.add(len) != 0 {
                    len += 1;
                }
            }
            
            let s = unsafe { 
                core::slice::from_raw_parts(s_ptr, len) 
            };
            
            let s_str = unsafe { 
                core::str::from_utf8_unchecked(s) 
            };
            
            driver.write_str(s_str);
            (len as u64, [0; 4])
        }
        4 => { // ENABLE_INTERRUPTS
            driver.enable_interrupts();
            (0, [0; 4])
        }
        5 => { // DISABLE_INTERRUPTS
            driver.disable_interrupts();
            (0, [0; 4])
        }
        6 => { // CLEAR_INTERRUPTS
            driver.clear_interrupts();
            (0, [0; 4])
        }
        _ => {
            (1, [0; 4]) // Error: unknown command
        }
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("PL011 UART Driver starting...");
    
    let mut driver = unsafe {
        match Pl011Uart::new() {
            Some(d) => d,
            None => {
                println!("Failed to initialize PL011 UART driver");
                exit(1);
            }
        }
    };
    
    driver.init(115200);
    println!("PL011 UART Driver initialized at 0x{:x}", PL011_UART_BASE);
    
    // Main driver loop
    loop {
        // In a real driver, we would:
        // 1. Wait for IPC messages from kernel
        // 2. Process commands
        // 3. Send responses back
        
        // For now, just demonstrate functionality
        driver.write_str("PL011 UART Driver ready\n");
        
        // Simple echo test
        if let Some(byte) = driver.read_byte() {
            driver.write_byte(byte);
        }
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("PL011 UART Driver panic: {}", info);
    exit(1);
}