use buddy_system_allocator::LockedHeap;

#[global_allocator]
static HEAP_ALLOCATOR: LockedHeap<32> = LockedHeap::<32>::new();

const HEAP_SIZE: usize = 0x20000; // 128KB heap

// Heap storage
static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];

pub fn init() {
    use crate::arch::console;

    console::write_line("[ALLOC] Starting heap initialization...");

    unsafe {
        // Get pointer to heap without creating a reference
        let heap_ptr = &HEAP as *const [u8; HEAP_SIZE] as *const u8 as usize;
        console::write_line("[ALLOC] Heap pointer obtained");

        // Simple debug output
        console::write_line("[ALLOC] Initializing heap allocator...");

        // Clear heap memory
        console::write_line("[ALLOC] Clearing heap memory...");
        let heap_raw_ptr = heap_ptr as *mut u8;
        core::ptr::write_bytes(heap_raw_ptr, 0, HEAP_SIZE);
        console::write_line("[ALLOC] Heap memory cleared");

        // Initialize the allocator
        console::write_line("[ALLOC] Calling buddy allocator init...");
        HEAP_ALLOCATOR.lock().init(heap_ptr, HEAP_SIZE);

        console::write_line("[ALLOC] Heap allocator initialized successfully");
    }
}

// Custom alloc error handler to get more info
#[alloc_error_handler]
fn alloc_error_handler(_layout: core::alloc::Layout) -> ! {
    use crate::arch::console;

    console::write_line("[ALLOC ERROR] Memory allocation failed!");
    console::write_line("[ALLOC ERROR] Heap allocator may not be initialized");
    console::write_line("[ALLOC ERROR] or heap memory is corrupted");

    loop {
        core::hint::spin_loop();
    }
}
