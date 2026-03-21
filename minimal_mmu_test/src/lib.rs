#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Simple UART functions (won't work without MMU, but we'll test MMU first)
unsafe fn uart_init() {
    // UART base address for QEMU virt machine
    let uart_base = 0x09000000 as *mut u32;
    
    // Simple initialization - just enable UART
    uart_base.add(0x30 / 4).write_volatile(0x301); // CR: UARTEN + TXE + RXE
}

unsafe fn uart_putc(c: u8) {
    let uart_base = 0x09000000 as *mut u32;
    
    // Wait until transmit FIFO is not full
    while uart_base.add(0x18 / 4).read_volatile() & (1 << 5) != 0 {
        // Busy wait
    }
    
    // Write character
    uart_base.write_volatile(c as u32);
}

unsafe fn uart_puts(s: &str) {
    for c in s.bytes() {
        uart_putc(c);
    }
}

// Simple MMU setup
fn enable_mmu_with_uart() -> bool {
    unsafe {
        // Create page tables on stack (simpler)
        let mut l0_table: [u64; 512] = [0; 512];
        let mut l1_table: [u64; 512] = [0; 512];
        let mut l2_table: [u64; 512] = [0; 512];
        
        // Map first 1GB as normal memory (identity mapping)
        // L0 entry 0 -> L1 table
        let l1_phys = &l1_table as *const _ as u64;
        l0_table[0] = l1_phys | (1 << 0) | (1 << 1); // VALID + TABLE
        
        // L1 entry 0 -> L2 table
        let l2_phys = &l2_table as *const _ as u64;
        l1_table[0] = l2_phys | (1 << 0) | (1 << 1); // VALID + TABLE
        
        // L2 entries: map 2MB blocks for first 1GB
        for i in 0..512 {
            let phys_addr = (i as u64) * 0x200000;  // 2MB blocks
            l2_table[i] = phys_addr | (1 << 0) | (1 << 10); // VALID + ACCESS
        }
        
        // Map UART as device memory (needs different attributes)
        // UART is at 0x09000000, which is in L0 index 0, L1 index 0, L2 index 72
        let uart_phys = 0x09000000u64;
        l2_table[72] = uart_phys | (1 << 0) | (1 << 10) | (1 << 2); // VALID + ACCESS + ATTR_INDEX=1 (device)
        
        // Configure MAIR_EL1
        let mair_value = 0xFF | (0x04 << 8); // Normal + Device memory
        asm!("msr mair_el1, {}", in(reg) mair_value);
        
        // Configure TCR_EL1
        let tcr_value = 16 | (16 << 16) | (1 << 23); // 48-bit VA, disable TTBR1
        asm!("msr tcr_el1, {}", in(reg) tcr_value);
        
        // Set TTBR0_EL1
        let ttbr0 = &l0_table as *const _ as u64;
        asm!("msr ttbr0_el1, {}", in(reg) ttbr0);
        
        // Invalidate TLB
        asm!("tlbi vmalle1");
        asm!("dsb sy");
        asm!("isb");
        
        // Enable MMU
        let sctlr: u64;
        asm!("mrs {}, sctlr_el1", out(reg) sctlr);
        asm!("msr sctlr_el1, {}", in(reg) sctlr | (1 << 0));
        asm!("isb");
        
        true
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Enable MMU
    let mmu_enabled = enable_mmu_with_uart();
    
    // Try to initialize UART (only works if MMU enabled correctly)
    unsafe {
        uart_init();
        
        if mmu_enabled {
            uart_puts("MMU enabled! UART should work.\r\n");
            uart_puts("Hello from AIiX with MMU!\r\n");
        }
    }
    
    // Hang forever
    loop {}
}