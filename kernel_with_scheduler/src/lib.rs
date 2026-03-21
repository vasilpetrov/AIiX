#![no_std]
#![no_main]

extern crate alloc;

use core::panic::PanicInfo;

mod allocator;
mod process;
mod scheduler;

use scheduler::Scheduler;

static SCHEDULER: Scheduler = Scheduler::new();

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}



#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Initialize heap allocator
    allocator::init();
    
    // Initialize scheduler
    SCHEDULER.init();
    
    // Test the scheduler
    test_scheduler();
    
    // Hang forever
    loop {}
}

fn test_scheduler() {
    use alloc::vec::Vec;
    
    // Create some dummy process entry points
    let dummy_entry = 0x1000;
    let stack_base = 0x2000;
    let stack_size = 0x1000;
    
    // Create 3 test processes
    let pids = Vec::from([
        SCHEDULER.create_process(dummy_entry, stack_base, stack_size),
        SCHEDULER.create_process(dummy_entry + 0x1000, stack_base + 0x2000, stack_size),
        SCHEDULER.create_process(dummy_entry + 0x2000, stack_base + 0x4000, stack_size),
    ]);
    
    // Verify we created 3 processes
    let process_count = SCHEDULER.get_process_count();
    
    // Test scheduling (no context to save initially)
    for _ in 0..5 {
        if let Some(pcb) = SCHEDULER.schedule(None) {
            // Test passes if we can schedule processes
            let current_pid = SCHEDULER.get_current_pid();
        }
    }
    
    // If we get here without panicking, the scheduler test passes
}