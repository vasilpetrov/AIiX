use core::arch::asm;

// Very simple MMU setup - just enable MMU with default identity mapping
// QEMU's virt machine might have some default mappings

pub fn init() {
    unsafe {
        // Set up a trivial identity mapping
        // Create a simple page table that maps everything 1:1
        
        // Allocate page table (4KB aligned)
        static mut PAGE_TABLE: [u64; 512] = [0; 512];
        let table_ptr = &raw mut PAGE_TABLE as *mut u64;
        
        // Create block entries for entire address space
        // Each entry maps 1GB, so 512 entries cover 512GB
        for i in 0..512 {
            let phys_addr = (i as u64) << 30; // 1GB blocks
            let entry = phys_addr | 
                       (1 << 0) |   // Valid
                       (0 << 1) |   // Block (not table)
                       (0 << 2) |   // Memory attribute index 0 (device)
                       (1 << 10) |  // Access flag
                       (0 << 11) |  // Not global
                       (3 << 8) |   // Inner shareable
                       (0 << 7) |   // Not user
                       (0 << 6) |   // Not read-only
                       (0 << 5);    // Not privileged execute never
            *table_ptr.add(i) = entry;
        }
        
        // Set MAIR (Memory Attribute Indirection Register)
        // Attribute 0: Device memory (nGnRnE)
        // Attribute 1: Normal memory (Write-back)
        let mair_value = (0x00 << 0) | (0xFF << 8);
        asm!("msr mair_el1, {}", in(reg) mair_value);
        
        // Set TCR (Translation Control Register)
        // 48-bit address space, 4KB granule
        let tcr_value = (16 << 0) |   // T0SZ = 16 (64-16=48 bits)
                       (16 << 16) |  // T1SZ = 16
                       (0 << 14) |   // TG0 = 0 (4KB)
                       (2 << 30) |   // TG1 = 2 (4KB)
                       (3 << 12) |   // SH0 = 3 (Inner shareable)
                       (3 << 28) |   // SH1 = 3
                       (1 << 10) |   // ORGN0 = 1 (Normal WB RAWA)
                       (1 << 8) |    // IRGN0 = 1
                       (1 << 26) |   // ORGN1 = 1
                       (1 << 24);    // IRGN1 = 1
        asm!("msr tcr_el1, {}", in(reg) tcr_value);
        
        // Set TTBR0 (Translation Table Base Register 0)
        asm!("msr ttbr0_el1, {}", in(reg) table_ptr as u64);
        
        // Invalidate TLB
        asm!("tlbi vmalle1");
        asm!("dsb sy");
        asm!("isb");
        
        // Read SCTLR
        let mut sctlr: u64;
        asm!("mrs {}, sctlr_el1", out(reg) sctlr);
        
        // Enable MMU and caches
        sctlr |= (1 << 0) |  // M = 1 (MMU enable)
                (1 << 2) |   // C = 1 (Data cache enable)
                (1 << 12);   // I = 1 (Instruction cache enable)
        
        // Write back SCTLR
        asm!("msr sctlr_el1, {}", in(reg) sctlr);
        
        // Synchronize
        asm!("isb");
    }
}