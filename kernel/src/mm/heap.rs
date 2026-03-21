use embedded_alloc::LlffHeap;
use spin::Mutex;

const HEAP_SIZE: usize = 1024 * 1024;

static HEAP: Mutex<LlffHeap> = Mutex::new(LlffHeap::empty());

pub fn init() {
    unsafe {
        let heap_start = 0xFFFF_8000_1000_0000 as *mut u8;
        HEAP.lock().init(heap_start, HEAP_SIZE);
        
        info!("Linked-list first-fit heap initialized at 0x{:x}", heap_start as usize);
    }
}

pub fn allocate(size: usize, align: usize) -> Option<*mut u8> {
    HEAP.lock().allocate_first_fit(size, align)
}

pub fn deallocate(ptr: *mut u8, size: usize, align: usize) {
    HEAP.lock().deallocate(ptr, size, align)
}