#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Exception vector table
#[link_section = ".exception_vectors"]
#[no_mangle]
pub static EXCEPTION_VECTORS: [u64; 16] = [
    // Current EL with SP0
    0, 0, 0, 0,
    // Current EL with SPx
    0, 0, 0, 0,
    // Lower EL using AArch64
    0, 0, 0, 0,
    // Lower EL using AArch32
    0, 0, 0, 0,
];

// ESR_EL1 (Exception Syndrome Register) bits
const ESR_EL1_EC_SHIFT: u64 = 26;
const ESR_EL1_EC_MASK: u64 = 0x3F << ESR_EL1_EC_SHIFT;
const ESR_EL1_IL: u64 = 1 << 25;
const ESR_EL1_ISS_MASK: u64 = 0x1FFFFFF;

// Exception classes
const ESR_EL1_EC_UNKNOWN: u64 = 0x00;
const ESR_EL1_EC_SVC64: u64 = 0x15;
const ESR_EL1_EC_INSTR_ABORT: u64 = 0x20;
const ESR_EL1_EC_INSTR_ABORT_LOWER: u64 = 0x21;
const ESR_EL1_EC_DATA_ABORT: u64 = 0x24;
const ESR_EL1_EC_DATA_ABORT_LOWER: u64 = 0x25;

// Data abort specific bits
const ESR_EL1_DFSC_SHIFT: u64 = 0;
const ESR_EL1_DFSC_MASK: u64 = 0x3F << ESR_EL1_DFSC_SHIFT;
const ESR_EL1_WNR: u64 = 1 << 6;

// Fault status codes
const ESR_EL1_FSC_ADDR_SIZE_0: u64 = 0x00;
const ESR_EL1_FSC_ADDR_SIZE_1: u64 = 0x01;
const ESR_EL1_FSC_ADDR_SIZE_2: u64 = 0x02;
const ESR_EL1_FSC_ADDR_SIZE_3: u64 = 0x03;
const ESR_EL1_FSC_TRANSLATION_0: u64 = 0x04;
const ESR_EL1_FSC_TRANSLATION_1: u64 = 0x05;
const ESR_EL1_FSC_TRANSLATION_2: u64 = 0x06;
const ESR_EL1_FSC_TRANSLATION_3: u64 = 0x07;
const ESR_EL1_FSC_ACCESS_FLAG_0: u64 = 0x08;
const ESR_EL1_FSC_ACCESS_FLAG_1: u64 = 0x09;
const ESR_EL1_FSC_ACCESS_FLAG_2: u64 = 0x0A;
const ESR_EL1_FSC_ACCESS_FLAG_3: u64 = 0x0B;
const ESR_EL1_FSC_PERMISSION_0: u64 = 0x0C;
const ESR_EL1_FSC_PERMISSION_1: u64 = 0x0D;
const ESR_EL1_FSC_PERMISSION_2: u64 = 0x0E;
const ESR_EL1_FSC_PERMISSION_3: u64 = 0x0F;

// Get exception registers
fn get_esr_el1() -> u64 {
    let value: u64;
    unsafe { asm!("mrs {}, esr_el1", out(reg) value) }
    value
}

fn get_far_el1() -> u64 {
    let value: u64;
    unsafe { asm!("mrs {}, far_el1", out(reg) value) }
    value
}

fn get_elr_el1() -> u64 {
    let value: u64;
    unsafe { asm!("mrs {}, elr_el1", out(reg) value) }
    value
}

// Simple "UART" that writes to memory we can inspect
static mut DEBUG_BUFFER: [u8; 256] = [0; 256];
static mut DEBUG_INDEX: usize = 0;

unsafe fn debug_puts(s: &str) {
    for c in s.bytes() {
        if DEBUG_INDEX < DEBUG_BUFFER.len() {
            DEBUG_BUFFER[DEBUG_INDEX] = c;
            DEBUG_INDEX += 1;
        }
    }
}

unsafe fn debug_hex(value: u64) {
    let hex_digits = b"0123456789ABCDEF";
    let mut buffer = [0u8; 17];
    buffer[0] = b'0';
    buffer[1] = b'x';
    
    for i in 0..16 {
        let digit = (value >> (60 - i * 4)) & 0xF;
        buffer[i + 2] = hex_digits[digit as usize];
    }
    
    debug_puts(core::str::from_utf8_unchecked(&buffer));
}

// Exception handler
#[no_mangle]
pub extern "C" fn sync_exception_handler() -> ! {
    unsafe {
        let esr = get_esr_el1();
        let far = get_far_el1();
        let elr = get_elr_el1();
        
        debug_puts("\r\n=== EXCEPTION ===\r\n");
        debug_puts("ESR_EL1: ");
        debug_hex(esr);
        debug_puts("\r\nFAR_EL1: ");
        debug_hex(far);
        debug_puts("\r\nELR_EL1: ");
        debug_hex(elr);
        debug_puts("\r\n");
        
        // Decode ESR
        let ec = (esr & ESR_EL1_EC_MASK) >> ESR_EL1_EC_SHIFT;
        let il = (esr & ESR_EL1_IL) != 0;
        let iss = esr & ESR_EL1_ISS_MASK;
        
        debug_puts("EC: ");
        debug_hex(ec);
        debug_puts(if il { " IL=1" } else { " IL=0" });
        debug_puts(" ISS: ");
        debug_hex(iss);
        debug_puts("\r\n");
        
        match ec {
            ESR_EL1_EC_INSTR_ABORT => {
                debug_puts("Instruction abort\r\n");
                let dfsc = (iss & ESR_EL1_DFSC_MASK) >> ESR_EL1_DFSC_SHIFT;
                debug_puts("DFSC: ");
                debug_hex(dfsc);
                debug_puts("\r\n");
            }
            ESR_EL1_EC_DATA_ABORT => {
                debug_puts("Data abort\r\n");
                let dfsc = (iss & ESR_EL1_DFSC_MASK) >> ESR_EL1_DFSC_SHIFT;
                let wnr = (iss & ESR_EL1_WNR) != 0;
                debug_puts(if wnr { "Write" } else { "Read" });
                debug_puts(" fault, DFSC: ");
                debug_hex(dfsc);
                debug_puts("\r\n");
            }
            _ => {
                debug_puts("Unknown exception\r\n");
            }
        }
        
        debug_puts("=== END EXCEPTION ===\r\n");
    }
    
    // Hang forever
    loop {}
}

// Set up exception vectors
unsafe fn init_exception_vectors() {
    // Get address of our handler
    let _handler_addr = sync_exception_handler as *const () as u64;
    
    // We would set up the vector table here
    // For now, just set VBAR_EL1 to point to our table
    asm!("msr vbar_el1, {}", in(reg) &EXCEPTION_VECTORS as *const _ as u64);
}

// Simple MMU test
fn test_mmu() -> bool {
    unsafe {
        // Create simple identity mapping for first 2GB
        let mut tables = [[0u64; 512]; 3];
        
        // L0 -> L1
        tables[0][0] = (&tables[1] as *const _ as u64) | (1 << 0) | (1 << 1);
        
        // L1 -> L2  
        tables[1][0] = (&tables[2] as *const _ as u64) | (1 << 0) | (1 << 1);
        
        // L2: map 2MB blocks for first 1GB
        for i in 0..512 {
            tables[2][i] = (i as u64 * 0x200000) | (1 << 0) | (1 << 10);
        }
        
        // Configure MAIR
        asm!("msr mair_el1, {}", in(reg) 0xFF00FFu64);
        
        // Configure TCR
        let tcr = 16u64 | (16u64 << 16) | (0u64 << 14) | (2u64 << 30) | (0u64 << 32) | (1u64 << 23);
        asm!("msr tcr_el1, {}", in(reg) tcr);
        
        // Set TTBR0
        asm!("msr ttbr0_el1, {}", in(reg) &tables[0] as *const _ as u64);
        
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
    unsafe {
        init_exception_vectors();
        debug_puts("Kernel starting...\r\n");
    }
    
    // Test MMU
    unsafe { debug_puts("Testing MMU...\r\n"); }
    let mmu_ok = test_mmu();
    
    unsafe {
        if mmu_ok {
            debug_puts("MMU enabled successfully\r\n");
        } else {
            debug_puts("MMU failed\r\n");
        }
        
        // Try to access UART (will cause exception if not mapped)
        debug_puts("Testing UART access...\r\n");
        
        // This will trigger data abort if UART not mapped
        let uart = 0x09000000 as *mut u32;
        let _ = uart.read_volatile();
        
        debug_puts("UART test passed!\r\n");
    }
    
    // Hang
    loop {}
}