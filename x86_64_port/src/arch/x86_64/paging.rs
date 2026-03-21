//! x86_64 Paging implementation
//! Port of AArch64 MMU to x86_64 Paging

use lazy_static::lazy_static;
use spin::Mutex;

/// Page size (same as AArch64)
pub const PAGE_SIZE: usize = 4096;

/// Memory types for x86_64 (simpler than AArch64)
pub const MT_NORMAL: u64 = 0; // Normal memory
pub const MT_DEVICE: u64 = 1; // Device memory (uncacheable)

/// x86_64 Paging structure (replaces AArch64 MMU)
pub struct Paging {
    // In x86_64, we use recursive mapping or physical memory allocator
    // For simplicity, we'll use identity mapping initially
}

impl Paging {
    /// Create new paging structure
    pub fn new() -> Self {
        Paging {}
    }

    /// Initialize paging (replaces mmu::init)
    pub fn init(&mut self) -> Result<(), &'static str> {
        // In x86_64, bootloader sets up initial paging
        // We'll assume identity mapping is already set up
        Ok(())
    }

    /// Map a range of virtual to physical addresses
    pub fn map_range(
        &mut self,
        virt_start: u64,
        phys_start: u64,
        size: usize,
        _memory_type: u64,
    ) -> Result<(), &'static str> {
        // For now, assume identity mapping
        // In real implementation, we would use FrameAllocator and Mapper
        if virt_start != phys_start {
            return Err("Non-identity mapping not implemented yet");
        }

        if size % PAGE_SIZE != 0 {
            return Err("Size not page-aligned");
        }

        Ok(())
    }

    /// Enable paging (in x86_64, already enabled by bootloader)
    pub fn enable(&self) -> bool {
        // Paging is already enabled by bootloader in x86_64
        true
    }

    /// Check if paging is enabled
    pub fn is_enabled() -> bool {
        // In x86_64, CR0.PG bit indicates paging
        // For now, assume it's enabled by bootloader
        true
    }

    /// Map kernel memory (simplified version)
    pub fn map_kernel(&mut self) -> Result<(), &'static str> {
        // Assume bootloader already mapped kernel
        Ok(())
    }
}

// Global paging instance
lazy_static! {
    pub static ref PAGING: Mutex<Paging> = Mutex::new(Paging::new());
}

/// Initialize paging (replaces mmu::init)
pub fn init() -> Result<(), &'static str> {
    let mut paging = PAGING.lock();
    paging.init()?;
    paging.map_kernel()?;
    Ok(())
}

/// Check if paging is enabled (replaces mmu::is_enabled)
pub fn is_enabled() -> bool {
    Paging::is_enabled()
}
