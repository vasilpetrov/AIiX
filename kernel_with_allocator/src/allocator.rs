use buddy_system_allocator::LockedHeap;

#[global_allocator]
static ALLOCATOR: LockedHeap<32> = LockedHeap::<32>::empty();

const HEAP_SIZE: usize = 1024 * 1024; // 1MB heap

pub fn init() {
    // Create a static array for the heap
    static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];
    
    unsafe {
        let heap_start = HEAP.as_mut_ptr() as usize;
        ALLOCATOR.lock().init(heap_start, HEAP_SIZE);
    }
    
    // Test allocation immediately
    test_allocation();
}

fn test_allocation() {
    use alloc::vec::Vec;
    
    // Simple test: allocate a small vector
    let mut test_vec = Vec::new();
    test_vec.push(1u32);
    test_vec.push(2);
    test_vec.push(3);
    test_vec.push(4);
    test_vec.push(5);
    
    // Verify the allocation worked
    let sum: u32 = test_vec.iter().sum();
    
    // The test passes if we get here without panicking
    // (sum should be 15: 1+2+3+4+5 = 15)
}