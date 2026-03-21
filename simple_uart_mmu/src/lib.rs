#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Simple function to write a character to memory (for debugging)
static mut DEBUG: [u8; 64] = [0; 64];
static mut DEBUG_POS: usize = 0;

unsafe fn debug_char(c: u8) {
    if DEBUG_POS < DEBUG.len() {
        DEBUG[DEBUG_POS] = c;
        DEBUG_POS += 1;
    }
}

unsafe fn debug_str(s: &str) {
    for c in s.bytes() {
        debug_char(c);
    }
}

unsafe fn debug_hex(value: u64) {
    let hex = b"0123456789ABCDEF";
    debug_char(b'0');
    debug_char(b'x');
    
    for i in 0..16 {
        let digit = (value >> (60 - i * 4)) & 0xF;
        debug_char(hex[digit as usize]);
    }
}

// Test 1: Try to access UART without MMU (should work in QEMU?)
unsafe fn test_uart_without_mmu() -> bool {
    debug_str("Test 1: UART without MMU\r\n");
    
    let uart = 0x09000000 as *mut u32;
    
    // Try to read UART flag register
    debug_str("Reading UART FR... ");
    let fr = uart.add(0x18 / 4).read_volatile();
    debug_hex(fr as u64);
    debug_str("\r\n");
    
    // Try to write to UART control register
    debug_str("Writing UART CR... ");
    uart.add(0x30 / 4).write_volatile(0x301); // UARTEN + TXE + RXE
    debug_str("OK\r\n");
    
    // Try to write a character
    debug_str("Writing char... ");
    uart.write_volatile(b'X' as u32);
    debug_str("OK\r\n");
    
    true
}

// Test 2: Enable MMU with identity mapping, then try UART
unsafe fn test_mmu_then_uart() -> bool {
    debug_str("\r\nTest 2: MMU then UART\r\n");
    
    // Create page tables on stack
    let mut l0 = [0u64; 512];
    let mut l1 = [0u64; 512]; 
    let mut l2 = [0u64; 512];
    
    // Identity map first 1GB as normal memory
    debug_str("Setting up page tables... ");
    
    // L0[0] -> L1
    l0[0] = (&l1 as *const _ as u64) | (1 << 0) | (1 << 1); // VALID + TABLE
    
    // L1[0] -> L2
    l1[0] = (&l2 as *const _ as u64) | (1 << 0) | (1 << 1); // VALID + TABLE
    
    // L2 entries: 2MB blocks for first 1GB
    for i in 0..512 {
        l2[i] = (i as u64 * 0x200000) | (1 << 0) | (1 << 10); // VALID + ACCESS
    }
    
    // Map UART as device memory (0x09000000)
    // This is in L0[0], L1[0], L2[72] (0x09000000 / 0x200000 = 72)
    debug_str("Mapping UART... ");
    l2[72] = 0x09000000 | (1 << 0) | (1 << 10) | (1 << 2); // VALID + ACCESS + ATTR_INDEX=1
    
    debug_str("OK\r\n");
    
    // Configure MAIR: index 0 = normal, index 1 = device
    debug_str("Configuring MAIR... ");
    asm!("msr mair_el1, {}", in(reg) 0xFF00FFu64);
    debug_str("OK\r\n");
    
    // Configure TCR
    debug_str("Configuring TCR... ");
    let tcr = 16u64 | (16u64 << 16) | (0u64 << 14) | (2u64 << 30) | (0u64 << 32) | (1u64 << 23);
    asm!("msr tcr_el1, {}", in(reg) tcr);
    debug_str("OK\r\n");
    
    // Set TTBR0
    debug_str("Setting TTBR0... ");
    asm!("msr ttbr0_el1, {}", in(reg) &l0 as *const _ as u64);
    debug_str("OK\r\n");
    
    // Invalidate TLB
    debug_str("Invalidating TLB... ");
    asm!("tlbi vmalle1");
    asm!("dsb sy");
    asm!("isb");
    debug_str("OK\r\n");
    
    // Enable MMU
    debug_str("Enabling MMU... ");
    let mut sctlr: u64;
    asm!("mrs {}, sctlr_el1", out(reg) sctlr);
    debug_hex(sctlr);
    debug_str(" -> ");
    asm!("msr sctlr_el1, {}", in(reg) sctlr | (1 << 0));
    asm!("isb");
    
    // Read back to verify
    asm!("mrs {}, sctlr_el1", out(reg) sctlr);
    debug_hex(sctlr);
    debug_str("\r\n");
    
    if (sctlr & (1 << 0)) == 0 {
        debug_str("ERROR: MMU not enabled!\r\n");
        return false;
    }
    
    debug_str("MMU enabled successfully\r\n");
    
    // Now try UART
    debug_str("Testing UART with MMU... ");
    let uart = 0x09000000 as *mut u32;
    
    // Initialize UART
    uart.add(0x30 / 4).write_volatile(0x301); // UARTEN + TXE + RXE
    
    // Write test message
    let test_msg = b"Hello from MMU!\r\n";
    for &c in test_msg {
        // Wait for TX FIFO not full
        while uart.add(0x18 / 4).read_volatile() & (1 << 5) != 0 {}
        uart.write_volatile(c as u32);
    }
    
    debug_str("SUCCESS!\r\n");
    true
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        debug_str("=== AIiX MMU/UART Test ===\r\n");
        
        // Test 1: UART without MMU
        if !test_uart_without_mmu() {
            debug_str("Test 1 FAILED\r\n");
        }
        
        // Test 2: MMU then UART  
        if !test_mmu_then_uart() {
            debug_str("Test 2 FAILED\r\n");
        }
        
        debug_str("=== Test Complete ===\r\n");
    }
    
    // Hang
    loop {}
}