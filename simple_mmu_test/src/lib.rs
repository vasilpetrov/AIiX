#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Simple MMU constants
const MAIR_EL1_ATTR0: u64 = 0xFF;       // Normal memory, Write-Back cacheable
const MAIR_EL1_ATTR1: u64 = 0x04 << 8;  // Device memory, nGnRnE

const TCR_EL1_T0SZ: u64 = 16;           // 48-bit address space
const TCR_EL1_T1SZ: u64 = 16 << 16;     // Same for TTBR1
const TCR_EL1_TG0: u64 = 0 << 14;       // 4KB granule for TTBR0
const TCR_EL1_TG1: u64 = 2 << 30;       // 4KB granule for TTBR1
const TCR_EL1_IPS: u64 = 0 << 32;       // 48-bit physical address size
const TCR_EL1_EPD1: u64 = 1 << 23;      // Disable TTBR1

const PTE_VALID: u64 = 1 << 0;          // Entry is valid
const PTE_TABLE: u64 = 1 << 1;          // Next level is a table
const PTE_ACCESS: u64 = 1 << 10;        // Access flag
const PTE_NON_GLOBAL: u64 = 1 << 11;    // Not global (ASID tagged)
const PTE_ATTR_INDEX: u64 = 1 << 2;     // Attribute index in MAIR_EL1
const PTE_ATTR_INDEX_SHIFT: u64 = 2;

const MT_DEVICE: u64 = 1;               // Device memory (nGnRnE)
const MT_NORMAL: u64 = 0;               // Normal memory (WB cacheable)

const PAGE_SIZE: usize = 4096;
const PT_ENTRIES: usize = 512;

#[repr(C, align(4096))]
struct PageTable {
    entries: [u64; PT_ENTRIES],
}

impl PageTable {
    const fn new() -> Self {
        PageTable {
            entries: [0; PT_ENTRIES],
        }
    }
    
    fn clear(&mut self) {
        for entry in self.entries.iter_mut() {
            *entry = 0;
        }
    }
    
    fn set_entry(&mut self, index: usize, entry: u64) {
        self.entries[index] = entry;
    }
}

fn get_sctlr_el1() -> u64 {
    let value: u64;
    unsafe {
        asm!("mrs {}, sctlr_el1", out(reg) value);
    }
    value
}

fn enable_mmu() -> bool {
    unsafe {
        // Create simple page tables with identity mapping for first 2GB
        let mut l0_table = PageTable::new();
        let mut l1_table = PageTable::new();
        let mut l2_table = PageTable::new();
        
        l0_table.clear();
        l1_table.clear();
        l2_table.clear();
        
        // Map first 1GB as normal memory (identity mapping)
        // L0 entry 0 -> L1 table
        let l1_phys = &l1_table as *const _ as u64;
        l0_table.set_entry(0, l1_phys | PTE_VALID | PTE_TABLE);
        
        // L1 entry 0 -> L2 table (maps 1GB)
        let l2_phys = &l2_table as *const _ as u64;
        l1_table.set_entry(0, l2_phys | PTE_VALID | PTE_TABLE);
        
        // L2 entries: map 2MB blocks for first 1GB
        for i in 0..512 {
            let phys_addr = (i as u64) * 0x200000;  // 2MB blocks
            let entry = phys_addr | PTE_VALID | PTE_ACCESS | PTE_NON_GLOBAL |
                       ((MT_NORMAL << PTE_ATTR_INDEX_SHIFT) & PTE_ATTR_INDEX);
            l2_table.set_entry(i, entry);
        }
        
        // Configure MAIR_EL1
        let mair_value = MAIR_EL1_ATTR0 | MAIR_EL1_ATTR1;
        asm!("msr mair_el1, {}", in(reg) mair_value);
        
        // Configure TCR_EL1
        let tcr_value = TCR_EL1_T0SZ | TCR_EL1_T1SZ | TCR_EL1_TG0 | 
                       TCR_EL1_TG1 | TCR_EL1_IPS | TCR_EL1_EPD1;
        asm!("msr tcr_el1, {}", in(reg) tcr_value);
        
        // Set TTBR0_EL1
        let ttbr0 = &l0_table as *const _ as u64;
        asm!("msr ttbr0_el1, {}", in(reg) ttbr0);
        
        // Invalidate TLB
        asm!("tlbi vmalle1");
        asm!("dsb sy");
        asm!("isb");
        
        // Enable MMU
        let sctlr = get_sctlr_el1();
        let sctlr = sctlr | (1 << 0);  // Set M bit (MMU enable)
        asm!("msr sctlr_el1, {}", in(reg) sctlr);
        asm!("isb");
        
        true
    }
}

fn is_mmu_enabled() -> bool {
    let sctlr = get_sctlr_el1();
    (sctlr & (1 << 0)) != 0
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Try to enable MMU
    let mmu_enabled = enable_mmu();
    
    // Check if MMU is actually enabled
    let is_enabled = is_mmu_enabled();
    
    // Hang forever
    loop {}
}