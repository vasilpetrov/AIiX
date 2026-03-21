use crate::mm::{VirtualAddress, PhysicalAddress};
use crate::proc::{Process, Capability};
use core::mem;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Elf64Ehdr {
    pub e_ident: [u8; 16],
    pub e_type: u16,
    pub e_machine: u16,
    pub e_version: u32,
    pub e_entry: u64,
    pub e_phoff: u64,
    pub e_shoff: u64,
    pub e_flags: u32,
    pub e_ehsize: u16,
    pub e_phentsize: u16,
    pub e_phnum: u16,
    pub e_shentsize: u16,
    pub e_shnum: u16,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Elf64Phdr {
    pub p_type: u32,
    pub p_flags: u32,
    pub p_offset: u64,
    pub p_vaddr: u64,
    pub p_paddr: u64,
    pub p_filesz: u64,
    pub p_memsz: u64,
    pub p_align: u64,
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProgramType {
    Null = 0,
    Load = 1,
    Dynamic = 2,
    Interp = 3,
    Note = 4,
    Shlib = 5,
    Phdr = 6,
    Tls = 7,
}

#[repr(u32)]
#[derive(Debug, Clone, Copy)]
pub enum SegmentFlags {
    Execute = 1,
    Write = 2,
    Read = 4,
}

#[derive(Debug)]
pub enum ElfError {
    InvalidMagic,
    NotElf64,
    NotExecutable,
    UnsupportedArch,
    InvalidProgramHeader,
    InvalidSegment,
    MemoryAllocationFailed,
    ReadError,
}

pub struct ElfLoader {
    buffer: &'static [u8],
}

impl ElfLoader {
    pub fn new(buffer: &'static [u8]) -> Self {
        Self { buffer }
    }
    
    pub fn validate(&self) -> Result<&Elf64Ehdr, ElfError> {
        if self.buffer.len() < mem::size_of::<Elf64Ehdr>() {
            return Err(ElfError::InvalidMagic);
        }
        
        let header = unsafe { &*(self.buffer.as_ptr() as *const Elf64Ehdr) };
        
        // Check ELF magic
        if header.e_ident[0] != 0x7F || 
           header.e_ident[1] != b'E' || 
           header.e_ident[2] != b'L' || 
           header.e_ident[3] != b'F' {
            return Err(ElfError::InvalidMagic);
        }
        
        // Check 64-bit
        if header.e_ident[4] != 2 {
            return Err(ElfError::NotElf64);
        }
        
        // Check little-endian
        if header.e_ident[5] != 1 {
            return Err(ElfError::InvalidMagic);
        }
        
        // Check version
        if header.e_ident[6] != 1 {
            return Err(ElfError::InvalidMagic);
        }
        
        // Check AArch64
        if header.e_machine != 0xB7 {
            return Err(ElfError::UnsupportedArch);
        }
        
        // Check executable
        if header.e_type != 2 && header.e_type != 3 {
            return Err(ElfError::NotExecutable);
        }
        
        Ok(header)
    }
    
    pub fn load(&self, capabilities: Capability) -> Result<Process, ElfError> {
        let header = self.validate()?;
        
        // Create new process
        let pid = crate::proc::create_process(capabilities)
            .ok_or(ElfError::MemoryAllocationFailed)?;
        
        let mut process = crate::proc::get_process(pid)
            .ok_or(ElfError::MemoryAllocationFailed)?;
        
        // Load program headers
        let phdr_start = header.e_phoff as usize;
        let phdr_size = header.e_phentsize as usize;
        let phdr_count = header.e_phnum as usize;
        
        if phdr_start + (phdr_size * phdr_count) > self.buffer.len() {
            return Err(ElfError::InvalidProgramHeader);
        }
        
        // Process each program header
        for i in 0..phdr_count {
            let offset = phdr_start + (i * phdr_size);
            let phdr = unsafe { &*(self.buffer.as_ptr().add(offset) as *const Elf64Phdr) };
            
            match ProgramType::try_from(phdr.p_type) {
                Ok(ProgramType::Load) => {
                    self.load_segment(&mut process, phdr)?;
                }
                Ok(ProgramType::Dynamic) | Ok(ProgramType::Interp) | Ok(ProgramType::Note) |
                Ok(ProgramType::Shlib) | Ok(ProgramType::Phdr) | Ok(ProgramType::Tls) => {
                    // Skip these for now
                }
                Ok(ProgramType::Null) => {
                    // Skip null segments
                }
                Err(_) => {
                    // Unknown segment type, skip
                }
            }
        }
        
        // Set entry point
        process.context.pc = header.e_entry;
        
        Ok(process)
    }
    
    fn load_segment(&self, process: &mut Process, phdr: &Elf64Phdr) -> Result<(), ElfError> {
        let file_start = phdr.p_offset as usize;
        let file_end = file_start + phdr.p_filesz as usize;
        let mem_start = phdr.p_vaddr as usize;
        let mem_end = mem_start + phdr.p_memsz as usize;
        
        if file_end > self.buffer.len() {
            return Err(ElfError::ReadError);
        }
        
        // Check alignment
        if phdr.p_align != 0 && (phdr.p_vaddr & (phdr.p_align - 1)) != 0 {
            return Err(ElfError::InvalidSegment);
        }
        
        if phdr.p_align != 0 && (phdr.p_offset & (phdr.p_align - 1)) != 0 {
            return Err(ElfError::InvalidSegment);
        }
        
        // Get segment data
        let segment_data = &self.buffer[file_start..file_end];
        
        // In a real implementation, we would:
        // 1. Allocate virtual memory at p_vaddr
        // 2. Copy segment_data into that memory
        // 3. Zero out the rest (p_memsz - p_filesz)
        // 4. Set appropriate page permissions based on p_flags
        
        // For now, just log the segment
        info!("ELF Load segment: vaddr=0x{:x}, filesz={}, memsz={}, flags=0x{:x}", 
              phdr.p_vaddr, phdr.p_filesz, phdr.p_memsz, phdr.p_flags);
        
        Ok(())
    }
    
    pub fn get_entry_point(&self) -> Result<u64, ElfError> {
        let header = self.validate()?;
        Ok(header.e_entry)
    }
    
    pub fn get_required_capabilities(&self) -> Result<Capability, ElfError> {
        let header = self.validate()?;
        
        let mut capabilities = Capability::minimal();
        
        // Scan program headers to determine required capabilities
        let phdr_start = header.e_phoff as usize;
        let phdr_size = header.e_phentsize as usize;
        let phdr_count = header.e_phnum as usize;
        
        for i in 0..phdr_count {
            let offset = phdr_start + (i * phdr_size);
            let phdr = unsafe { &*(self.buffer.as_ptr().add(offset) as *const Elf64Phdr) };
            
            if phdr.p_type == ProgramType::Load as u32 {
                // Check segment flags
                let flags = phdr.p_flags;
                
                // If executable segment, might need special capabilities
                if flags & SegmentFlags::Execute as u32 != 0 {
                    capabilities.can_modify_kernel = false; // Userspace code
                }
                
                // If writable segment
                if flags & SegmentFlags::Write as u32 != 0 {
                    capabilities.can_allocate_memory = true;
                }
            }
        }
        
        // All ELF executables need memory allocation capability
        capabilities.can_allocate_memory = true;
        
        Ok(capabilities)
    }
}

impl TryFrom<u32> for ProgramType {
    type Error = ();
    
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ProgramType::Null),
            1 => Ok(ProgramType::Load),
            2 => Ok(ProgramType::Dynamic),
            3 => Ok(ProgramType::Interp),
            4 => Ok(ProgramType::Note),
            5 => Ok(ProgramType::Shlib),
            6 => Ok(ProgramType::Phdr),
            7 => Ok(ProgramType::Tls),
            _ => Err(()),
        }
    }
}

pub fn init() {
    info!("ELF loader initialized");
}

pub fn load_elf(buffer: &'static [u8], capabilities: Capability) -> Result<Process, ElfError> {
    let loader = ElfLoader::new(buffer);
    loader.load(capabilities)
}

pub fn validate_elf(buffer: &'static [u8]) -> Result<(), ElfError> {
    let loader = ElfLoader::new(buffer);
    loader.validate()?;
    Ok(())
}