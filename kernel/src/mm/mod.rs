use buddy_system_allocator::LockedHeap;
use core::alloc::Layout;
use spin::Mutex;

pub mod frame;
pub mod heap;

static HEAP_ALLOCATOR: LockedHeap<32> = LockedHeap::empty();
static mut HEAP_START: usize = 0;
static mut HEAP_SIZE: usize = 0;

pub fn init() {
    unsafe {
        HEAP_START = 0xFFFF_8000_0000_0000;
        HEAP_SIZE = 64 * 1024 * 1024;
        
        HEAP_ALLOCATOR.lock().init(HEAP_START, HEAP_SIZE);
        
        info!("Heap initialized at 0x{:x} ({} MB)", HEAP_START, HEAP_SIZE / (1024 * 1024));
    }
    
    frame::init();
}

#[global_allocator]
static ALLOCATOR: LockedHeap<32> = HEAP_ALLOCATOR;

#[alloc_error_handler]
fn alloc_error_handler(layout: Layout) -> ! {
    panic!("Allocation error: {:?}", layout);
}

pub struct PhysicalAddress(usize);
pub struct VirtualAddress(usize);

impl PhysicalAddress {
    pub fn new(addr: usize) -> Self {
        Self(addr)
    }
    
    pub fn as_usize(&self) -> usize {
        self.0
    }
}

impl VirtualAddress {
    pub fn new(addr: usize) -> Self {
        Self(addr)
    }
    
    pub fn as_usize(&self) -> usize {
        self.0
    }
    
    pub fn to_physical(&self) -> Option<PhysicalAddress> {
        if self.0 >= 0xFFFF_8000_0000_0000 {
            Some(PhysicalAddress::new(self.0 - 0xFFFF_8000_0000_0000))
        } else {
            None
        }
    }
}