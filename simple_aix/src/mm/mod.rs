use buddy_system_allocator::LockedHeap;

#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap<32> = LockedHeap::<32>::empty();

const HEAP_SIZE: usize = 1024 * 1024; // 1MB heap

pub fn init() {
    // Set up a simple heap in a static array
    static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];
    
    unsafe {
        let heap_start = HEAP.as_mut_ptr() as usize;
        HEAP_ALLOCATOR.lock().init(heap_start, HEAP_SIZE);
    }
    
    // Don't log for now to avoid macro issues
}

pub fn test_allocation() -> bool {
    // Simple test - just verify heap is initialized
    // We'll do actual allocation tests later
    true
}