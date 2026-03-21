use cortex_a::registers::*;
use tock_registers::interfaces::{Readable, Writeable, ReadWriteable};
use aarch64_cpu::registers::{Readable as Aarch64Readable, Writeable as Aarch64Writeable};

pub mod mmu;
pub mod exceptions;
pub mod boot;
pub mod interrupts;
pub mod rpi4_memory;
pub mod mailbox;
pub mod hdmi;
pub mod framebuffer;

pub fn early_init() {
    unsafe {
        core::arch::asm!(
            "mov x0, #0",
            "msr spsel, x0",
            options(nostack, nomem)
        );
    }
    
    init_uart();
    exceptions::init();
    interrupts::init();
    
    // Initialize HDMI display if configured
    init_hdmi();
    
    info!("ARM64 early initialization complete");
}

fn init_hdmi() {
    // Try to initialize HDMI display
    match framebuffer::init() {
        Ok(()) => {
            info!("HDMI display initialized successfully");
            
            // Clear screen with dark gray background
            if let Err(e) = framebuffer::clear(0x202020) {
                warn!("Failed to clear HDMI display: {:?}", e);
            }
        }
        Err(e) => {
            warn!("Failed to initialize HDMI display: {:?}", e);
            warn!("Falling back to serial console only");
        }
    }
}

pub fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!("wfe");
        }
    }
}

fn init_uart() {
    use rpi4_memory::PL011_UART_BASE;
    use rpi4_memory::pl011;
    
    unsafe {
        let ptr = PL011_UART_BASE as *mut u32;
        
        // Disable UART
        ptr.add(pl011::CR / 4).write_volatile(0x00);
        
        // Clear pending interrupts
        ptr.add(pl011::ICR / 4).write_volatile(0x7FF);
        
        // Set baud rate to 115200
        // UART clock = 48MHz, baud = 115200
        // IBRD = 48_000_000 / (16 * 115200) = 26
        // FBRD = floor(0.0417 * 64 + 0.5) = 3
        ptr.add(pl011::IBRD / 4).write_volatile(26);
        ptr.add(pl011::FBRD / 4).write_volatile(3);
        
        // Set line control: 8 bits, no parity, FIFO enabled
        ptr.add(pl011::LCR_H / 4).write_volatile(pl011::lcr_h::WLEN_8 | pl011::lcr_h::FEN);
        
        // Enable UART, TX, RX
        ptr.add(pl011::CR / 4).write_volatile(pl011::cr::UARTEN | pl011::cr::TXE | pl011::cr::RXE);
        
        info!("PL011 UART initialized at 0x{:x}", PL011_UART_BASE);
    }
}

pub fn putchar(c: u8) {
    use rpi4_memory::PL011_UART_BASE;
    use rpi4_memory::pl011;
    
    unsafe {
        let ptr = PL011_UART_BASE as *mut u32;
        
        // Wait for TX FIFO not full
        while ptr.add(pl011::FR / 4).read_volatile() & pl011::fr::TXFF != 0 {}
        
        ptr.add(pl011::DR / 4).write_volatile(c as u32);
    }
}

pub fn getchar() -> Option<u8> {
    use rpi4_memory::PL011_UART_BASE;
    use rpi4_memory::pl011;
    
    unsafe {
        let ptr = PL011_UART_BASE as *mut u32;
        
        // Check if RX FIFO not empty
        if ptr.add(pl011::FR / 4).read_volatile() & pl011::fr::RXFE == 0 {
            Some(ptr.add(pl011::DR / 4).read_volatile() as u8)
        } else {
            None
        }
    }
}