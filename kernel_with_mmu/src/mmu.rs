use core::arch::asm;

// AArch64 MMU constants
const TCR_EL1_T0SZ: u64 = 16;           // 48-bit address space (64 - 16 = 48)
const TCR_EL1_T1SZ: u64 = 16 << 16;     // Same for TTBR1
const TCR_EL1_TG0: u64 = 0 << 14;       // 4KB granule for TTBR0
const TCR_EL1_TG1: u64 = 2 << 30;       // 4KB granule for TTBR1
const TCR_EL1_IPS: u64 = 0 << 32;       // 48-bit physical address size
const TCR_EL1_EPD0: u64 = 0;            // Enable TTBR0
const TCR_EL1_EPD1: u64 = 1 << 23;      // Disable TTBR1 (we only use TTBR0)

// Memory attributes
const MAIR_EL1_ATTR0: u64 = 0xFF;       // Normal memory, Write-Back cacheable
const MAIR_EL1_ATTR1: u64 = 0x04 << 8;  // Device memory, nGnRnE

// Page table entry flags
const PTE_VALID: u64 = 1 << 0;          // Entry is valid
const PTE_TABLE: u64 = 1 << 1;          // Next level is a table
const PTE_BLOCK: u64 = 0 << 1;          // Entry is a block (not a table)
const PTE_ACCESS: u64 = 1 << 10;        // Access flag
const PTE_NON_GLOBAL: u64 = 1 << 11;    // Not global (ASID tagged)
const PTE_ATTR_INDEX: u64 = 1 << 2;     // Attribute index in MAIR_EL1
const PTE_ATTR_INDEX_SHIFT: u64 = 2;

// Memory types
const MT_DEVICE: u64 = 1;               // Device memory (nGnRnE)
const MT_NORMAL: u64 = 0;               // Normal memory (WB cacheable)

// Page sizes
const PAGE_SIZE: usize = 4096;
const PAGE_MASK: usize = PAGE_SIZE - 1;

// Number of entries per page table (512 for 4KB pages with 8-byte entries)
const PT_ENTRIES: usize = 512;

// Page table entry
#[repr(C, align(4096))]
pub struct PageTable {
    entries: [u64; PT_ENTRIES],
}

impl PageTable {
    pub const fn new() -> Self {
        PageTable {
            entries: [0; PT_ENTRIES],
        }
    }
    
    pub fn clear(&mut self) {
        for entry in self.entries.iter_mut() {
            *entry = 0;
        }
    }
    
    pub fn set_entry(&mut self, index: usize, entry: u64) {
        self.entries[index] = entry;
    }
    
    pub fn get_entry(&self, index: usize) -> u64 {
        self.entries[index]
    }
}

pub struct MMU {
    // Level 0-3 page tables (4-level hierarchy)
    l0_table: PageTable,
    l1_tables: [Option<PageTable>; PT_ENTRIES],
    l2_tables: [Option<PageTable>; PT_ENTRIES * PT_ENTRIES],
    // Note: We don't pre-allocate all L3 tables, just create as needed
}

impl MMU {
    pub fn new() -> Self {
        MMU {
            l0_table: PageTable::new(),
            l1_tables: [const { None }; PT_ENTRIES],
            l2_tables: [const { None }; PT_ENTRIES * PT_ENTRIES],
        }
    }
    
    pub fn init(&mut self) {
        // Clear all tables
        self.l0_table.clear();
        
        // We'll set up identity mapping in map_range()
    }
    
    pub fn map_range(&mut self, virt_start: u64, phys_start: u64, size: usize, memory_type: u64) -> Result<(), &'static str> {
        if virt_start as usize & PAGE_MASK != 0 {
            return Err("Virtual address not page-aligned");
        }
        if phys_start as usize & PAGE_MASK != 0 {
            return Err("Physical address not page-aligned");
        }
        if size & PAGE_MASK != 0 {
            return Err("Size not page-aligned");
        }
        
        let pages = size / PAGE_SIZE;
        
        for i in 0..pages {
            let virt_addr = virt_start + (i * PAGE_SIZE) as u64;
            let phys_addr = phys_start + (i * PAGE_SIZE) as u64;
            
            self.map_page(virt_addr, phys_addr, memory_type)?;
        }
        
        Ok(())
    }
    
    fn map_page(&mut self, virt_addr: u64, phys_addr: u64, memory_type: u64) -> Result<(), &'static str> {
        // Extract table indices from virtual address (48-bit address space)
        let l0_index = (virt_addr >> 39) & 0x1FF;
        let l1_index = (virt_addr >> 30) & 0x1FF;
        let _l2_index = (virt_addr >> 21) & 0x1FF;
        let l3_index = (virt_addr >> 12) & 0x1FF;
        
        // Get or create L1 table
        let _l1_table = self.get_or_create_l1(l0_index as usize)?;
        
        // Get or create L2 table
        let l2_table = self.get_or_create_l2(l0_index as usize, l1_index as usize)?;
        
        // Create L3 entry (4KB page)
        let entry = phys_addr | PTE_VALID | PTE_ACCESS | PTE_NON_GLOBAL |
                   ((memory_type << PTE_ATTR_INDEX_SHIFT) & PTE_ATTR_INDEX);
        
        // Set L3 entry in L2 table
        l2_table.set_entry(l3_index as usize, entry);
        
        Ok(())
    }
    
    fn get_or_create_l1(&mut self, l0_index: usize) -> Result<&mut PageTable, &'static str> {
        if self.l1_tables[l0_index].is_none() {
            // Create new L1 table
            let mut new_table = PageTable::new();
            new_table.clear();
            
            // For identity mapping, virtual address = physical address
            // This assumes the page table is in memory that's already accessible
            let l1_table_phys = &new_table as *const _ as u64;
            let l0_entry = l1_table_phys | PTE_VALID | PTE_TABLE;
            self.l0_table.set_entry(l0_index, l0_entry);
            
            self.l1_tables[l0_index] = Some(new_table);
        }
        
        Ok(self.l1_tables[l0_index].as_mut().unwrap())
    }
    
    fn get_or_create_l2(&mut self, l0_index: usize, l1_index: usize) -> Result<&mut PageTable, &'static str> {
        let l2_index = l0_index * PT_ENTRIES + l1_index;
        
        if self.l2_tables[l2_index].is_none() {
            // Create new L2 table
            let mut new_table = PageTable::new();
            new_table.clear();
            
            // For identity mapping, virtual address = physical address
            let l2_table_phys = &new_table as *const _ as u64;
            
            // Get L1 table
            let l1_table = self.get_or_create_l1(l0_index)?;
            
            // Create L1 entry pointing to L2 table
            let l1_entry = l2_table_phys | PTE_VALID | PTE_TABLE;
            l1_table.set_entry(l1_index, l1_entry);
            
            self.l2_tables[l2_index] = Some(new_table);
        }
        
        Ok(self.l2_tables[l2_index].as_mut().unwrap())
    }
    
    pub fn enable(&self) {
        unsafe {
            // Configure MAIR_EL1 (Memory Attribute Indirection Register)
            let mair_value = MAIR_EL1_ATTR0 | MAIR_EL1_ATTR1;
            asm!("msr mair_el1, {}", in(reg) mair_value);
            
            // Configure TCR_EL1 (Translation Control Register)
            let tcr_value = TCR_EL1_T0SZ | TCR_EL1_T1SZ | TCR_EL1_TG0 | 
                           TCR_EL1_TG1 | TCR_EL1_IPS | TCR_EL1_EPD1;
            asm!("msr tcr_el1, {}", in(reg) tcr_value);
            
            // Set TTBR0_EL1 (Translation Table Base Register 0)
            let ttbr0 = &self.l0_table as *const _ as u64;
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
            
            // After MMU enable, we need to continue executing at same address
            // The identity mapping ensures this works
        }
    }
    
    pub fn map_kernel(&mut self) -> Result<(), &'static str> {
        // Map kernel code/data region (0x40080000 to 0x40200000 = 1.5MB)
        // This covers the kernel binary loaded by QEMU
        self.map_range(0x40080000, 0x40080000, 0x180000, MT_NORMAL)?;
        
        // Map low memory (0x40000000-0x40080000) for any early boot code
        self.map_range(0x40000000, 0x40000000, 0x80000, MT_NORMAL)?;
        
        // Map UART as device memory
        self.map_range(0x09000000, 0x09000000, PAGE_SIZE, MT_DEVICE)?;
        
        // Map page tables themselves (they're in .bss section)
        // We need to map the memory where page tables reside
        // For simplicity, map a large region that covers them
        self.map_range(0x40200000, 0x40200000, 0x100000, MT_NORMAL)?;
        
        Ok(())
    }
}

unsafe fn get_sctlr_el1() -> u64 {
    let value: u64;
    asm!("mrs {}, sctlr_el1", out(reg) value);
    value
}

// Global MMU instance
static mut MMU: Option<MMU> = None;

pub fn init() -> Result<(), &'static str> {
    unsafe {
        MMU = Some(MMU::new());
        let mmu = MMU.as_mut().unwrap();
        mmu.init();
        mmu.map_kernel()?;
        mmu.enable();
        Ok(())
    }
}

pub fn is_enabled() -> bool {
    unsafe {
        let sctlr = get_sctlr_el1();
        (sctlr & (1 << 0)) != 0
    }
}