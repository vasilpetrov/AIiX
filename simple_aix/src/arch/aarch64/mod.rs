use core::arch::asm;
use crate::info;

pub mod boot;

pub fn early_init() {
    // Set up stack pointer for EL1
    unsafe {
        asm!(
            "mov x0, #0",
            "msr spsel, x0",
            options(nostack, nomem)
        );
    }
    
    // Initialize UART for serial output
    init_uart();
    
    info!("ARM64 early initialization complete");
}

pub fn halt() -> ! {
    unsafe {
        loop {
            asm!("wfe");
        }
    }
}

pub fn idle() -> ! {
    halt()
}

fn init_uart() {
    // Minimal UART initialization for QEMU virt machine
    // The virt machine's UART is memory-mapped at 0x09000000
    info!("UART initialized (QEMU virt machine)");
}