use cortex_a::registers::*;
use tock_registers::interfaces::{Readable, Writeable};
use crate::mm::{PhysicalAddress, VirtualAddress};
use crate::mm::frame;

const PAGE_SIZE: usize = 4096;
const TABLE_ENTRIES: usize = 512;
const PAGE_SHIFT: usize = 12;

#[repr(align(4096))]
#[derive(Debug)]
pub struct PageTable {
    entries: [u64; TABLE_ENTRIES],
}

impl PageTable {
    pub const fn new() -> Self {
        Self {
            entries: [0; TABLE_ENTRIES],
        }
    }
    
    pub fn allocate() -> Option<&'static mut Self> {
        frame::allocate_frame().map(|phys| {
            let virt = phys.as_usize() + 0xFFFF_8000_0000_0000;
            let table = unsafe { &mut *(virt as *mut PageTable) };
            table.entries = [0; TABLE_ENTRIES];
            table
        })
    }
    
    fn entry_index(vaddr: usize, level: usize) -> usize {
        match level {
            0 => (vaddr >> 39) & 0x1FF,
            1 => (vaddr >> 30) & 0x1FF,
            2 => (vaddr >> 21) & 0x1FF,
            3 => (vaddr >> 12) & 0x1FF,
            _ => 0,
        }
    }
    
    fn get_or_create_next_level(&mut self, index: usize, flags: u64) -> Option<&'static mut PageTable> {
        let entry = &mut self.entries[index];
        
        if *entry & 0x1 == 0 {
            let next_table = PageTable::allocate()?;
            *entry = (next_table as *const _ as usize - 0xFFFF_8000_0000_0000) as u64 | flags | 0x3;
            Some(next_table)
        } else {
            let phys_addr = (*entry & !0xFFF) as usize;
            let virt_addr = phys_addr + 0xFFFF_8000_0000_0000;
            Some(unsafe { &mut *(virt_addr as *mut PageTable) })
        }
    }
    
    pub fn map(&mut self, vaddr: VirtualAddress, paddr: PhysicalAddress, flags: u64) -> Result<(), &'static str> {
        let vaddr = vaddr.as_usize();
        let paddr = paddr.as_usize();
        
        if vaddr & 0xFFF != paddr & 0xFFF {
            return Err("Addresses not aligned");
        }
        
        let l0_index = Self::entry_index(vaddr, 0);
        let l1_index = Self::entry_index(vaddr, 1);
        let l2_index = Self::entry_index(vaddr, 2);
        let l3_index = Self::entry_index(vaddr, 3);
        
        let l1_table = self.get_or_create_next_level(l0_index, 0)?;
        let l2_table = l1_table.get_or_create_next_level(l1_index, 0)?;
        let l3_table = l2_table.get_or_create_next_level(l2_index, 0)?;
        
        l3_table.entries[l3_index] = (paddr as u64) | flags | 0x3;
        
        Ok(())
    }
    
    pub fn unmap(&mut self, vaddr: VirtualAddress) -> Result<(), &'static str> {
        let vaddr = vaddr.as_usize();
        
        let l0_index = Self::entry_index(vaddr, 0);
        let l1_index = Self::entry_index(vaddr, 1);
        let l2_index = Self::entry_index(vaddr, 2);
        let l3_index = Self::entry_index(vaddr, 3);
        
        if self.entries[l0_index] & 0x1 == 0 {
            return Err("Page not mapped");
        }
        
        let l1_phys = (self.entries[l0_index] & !0xFFF) as usize;
        let l1_virt = l1_phys + 0xFFFF_8000_0000_0000;
        let l1_table = unsafe { &mut *(l1_virt as *mut PageTable) };
        
        if l1_table.entries[l1_index] & 0x1 == 0 {
            return Err("Page not mapped");
        }
        
        let l2_phys = (l1_table.entries[l1_index] & !0xFFF) as usize;
        let l2_virt = l2_phys + 0xFFFF_8000_0000_0000;
        let l2_table = unsafe { &mut *(l2_virt as *mut PageTable) };
        
        if l2_table.entries[l2_index] & 0x1 == 0 {
            return Err("Page not mapped");
        }
        
        let l3_phys = (l2_table.entries[l2_index] & !0xFFF) as usize;
        let l3_virt = l3_phys + 0xFFFF_8000_0000_0000;
        let l3_table = unsafe { &mut *(l3_virt as *mut PageTable) };
        
        l3_table.entries[l3_index] = 0;
        
        Ok(())
    }
    
    pub fn translate(&self, vaddr: VirtualAddress) -> Option<PhysicalAddress> {
        let vaddr = vaddr.as_usize();
        
        let l0_index = Self::entry_index(vaddr, 0);
        if self.entries[l0_index] & 0x1 == 0 {
            return None;
        }
        
        let l1_phys = (self.entries[l0_index] & !0xFFF) as usize;
        let l1_virt = l1_phys + 0xFFFF_8000_0000_0000;
        let l1_table = unsafe { &*(l1_virt as *const PageTable) };
        
        let l1_index = Self::entry_index(vaddr, 1);
        if l1_table.entries[l1_index] & 0x1 == 0 {
            return None;
        }
        
        let l2_phys = (l1_table.entries[l1_index] & !0xFFF) as usize;
        let l2_virt = l2_phys + 0xFFFF_8000_0000_0000;
        let l2_table = unsafe { &*(l2_virt as *const PageTable) };
        
        let l2_index = Self::entry_index(vaddr, 2);
        if l2_table.entries[l2_index] & 0x1 == 0 {
            return None;
        }
        
        let l3_phys = (l2_table.entries[l2_index] & !0xFFF) as usize;
        let l3_virt = l3_phys + 0xFFFF_8000_0000_0000;
        let l3_table = unsafe { &*(l3_virt as *const PageTable) };
        
        let l3_index = Self::entry_index(vaddr, 3);
        if l3_table.entries[l3_index] & 0x1 == 0 {
            return None;
        }
        
        let phys_addr = (l3_table.entries[l3_index] & !0xFFF) as usize;
        Some(PhysicalAddress::new(phys_addr))
    }
}

pub fn init() {
    info!("Initializing MMU");
    
    let root_table = PageTable::allocate().expect("Failed to allocate root page table");
    
    unsafe {
        let phys_addr = root_table as *const _ as usize - 0xFFFF_8000_0000_0000;
        
        TTBR1_EL1.set(phys_addr as u64);
        
        let tcr = TCR_EL1.read();
        TCR_EL1.write(tcr);
        
        MAIR_EL1.write(
            MAIR_EL1::Attr0_Device::nonGathering_nonReordering_EarlyWriteAck +
            MAIR_EL1::Attr1_Normal_Inner::WriteBack_NonTransient_ReadWriteAlloc +
            MAIR_EL1::Attr1_Normal_Outer::WriteBack_NonTransient_ReadWriteAlloc
        );
        
        SCTLR_EL1.modify(SCTLR_EL1::M::Enable);
        
        info!("MMU enabled with root table at 0x{:x}", phys_addr);
    }
    
    identity_map_kernel(root_table);
}

fn identity_map_kernel(root_table: &mut PageTable) {
    let kernel_start = 0xFFFF_8000_0000_0000;
    let kernel_end = kernel_start + 64 * 1024 * 1024;
    
    for addr in (kernel_start..kernel_end).step_by(PAGE_SIZE) {
        let vaddr = VirtualAddress::new(addr);
        let paddr = PhysicalAddress::new(addr - 0xFFFF_8000_0000_0000);
        
        let flags = 0x600 | 0xC; // AF=1, SH=11, AP=01, AttrIndx=0
        
        if root_table.map(vaddr, paddr, flags).is_err() {
            error!("Failed to map kernel page at 0x{:x}", addr);
        }
    }
    
    info!("Identity mapped kernel region 0x{:x}-0x{:x}", kernel_start, kernel_end);
}

pub fn map_page(vaddr: VirtualAddress, paddr: PhysicalAddress, flags: u64) -> Result<(), &'static str> {
    unsafe {
        let root_phys = TTBR1_EL1.get() as usize;
        let root_virt = root_phys + 0xFFFF_8000_0000_0000;
        let root_table = &mut *(root_virt as *mut PageTable);
        
        root_table.map(vaddr, paddr, flags)
    }
}

pub fn unmap_page(vaddr: VirtualAddress) -> Result<(), &'static str> {
    unsafe {
        let root_phys = TTBR1_EL1.get() as usize;
        let root_virt = root_phys + 0xFFFF_8000_0000_0000;
        let root_table = &mut *(root_virt as *mut PageTable);
        
        root_table.unmap(vaddr)
    }
}

pub fn translate(vaddr: VirtualAddress) -> Option<PhysicalAddress> {
    unsafe {
        let root_phys = TTBR1_EL1.get() as usize;
        let root_virt = root_phys + 0xFFFF_8000_0000_0000;
        let root_table = &*(root_virt as *const PageTable);
        
        root_table.translate(vaddr)
    }
}