#![no_std]
#![no_main]

extern crate alloc;

use core::panic::PanicInfo;

mod allocator;
mod process;
mod scheduler;
mod syscall;
mod exceptions;

use scheduler::SCHEDULER;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Initialize heap allocator
    allocator::init();
    
    // Initialize exception vectors
    unsafe {
        exceptions::init_exception_vectors();
    }
    
    // Initialize scheduler
    SCHEDULER.init();
    
    // Test the syscall interface
    test_syscalls();
    
    // Hang forever
    loop {}
}

fn test_syscalls() {
    // Create a test process
    let dummy_entry = 0x1000;
    let stack_base = 0x2000;
    let stack_size = 0x1000;
    
    let _pid = SCHEDULER.create_process(dummy_entry, stack_base, stack_size);
    
    // Test syscall interface by simulating a syscall
    let mut test_regs = syscall::SyscallRegisters::new();
    
    // Test getpid syscall
    test_regs.x0 = 3;  // getpid syscall number
    syscall::handle_syscall(&mut test_regs);
    
    // Test yield syscall
    test_regs.x0 = 4;  // yield syscall number
    syscall::handle_syscall(&mut test_regs);
    
    // Test exit syscall
    test_regs.x0 = 1;  // exit syscall number
    test_regs.x1 = 0;  // exit status
    syscall::handle_syscall(&mut test_regs);
    
    // If we get here without panicking, the syscall test passes
}