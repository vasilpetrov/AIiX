#![no_std]
#![no_main]

extern crate alloc;

use core::panic::PanicInfo;

mod allocator;
mod process;
mod scheduler;
mod syscall;
mod exceptions;
mod ipc;
mod uart;
mod mmu;

use scheduler::SCHEDULER;
use ipc::IPC;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // Try to output panic message via UART (if MMU is enabled)
    if mmu::is_enabled() {
        uart::puts("\r\n*** KERNEL PANIC ***\r\n");
        uart::puts("System halted due to panic\r\n");
    }
    
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Initialize MMU first (required for UART access)
    match mmu::init() {
        Ok(()) => {
            // MMU enabled successfully
            if mmu::is_enabled() {
                // Now we can safely initialize UART
                uart::init();
                
                // Test MMU status
                uart::println("MMU enabled successfully!");
            } else {
                // MMU not enabled - something went wrong
                // We'll continue but UART won't work
            }
        }
        Err(_e) => {
            // MMU initialization failed
            // We'll continue without MMU (UART won't work)
        }
    }
    
    // Initialize heap allocator
    allocator::init();
    
    // Initialize exception vectors
    unsafe {
        exceptions::init_exception_vectors();
    }
    
    // Initialize scheduler
    SCHEDULER.init();
    
    // Initialize IPC
    IPC.init();
    
    // Test UART output (only works if MMU enabled)
    test_uart();
    
    // Test the syscall interface
    test_syscalls();
    
    // Test IPC
    test_ipc();
    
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

fn test_uart() {
    // Test basic UART output (only if MMU enabled)
    if mmu::is_enabled() {
        uart::println("Testing UART output...");
        uart::println("Hello from AIiX kernel with MMU!");
        
        // Test formatted output
        uart::print("Kernel version: ");
        uart::println("0.1.0");
        
        // Test write syscall with UART
        let mut test_regs = syscall::SyscallRegisters::new();
        test_regs.x0 = 0;  // write syscall number
        test_regs.x1 = 1;  // stdout
        test_regs.x2 = 0x1234;  // dummy buffer pointer
        test_regs.x3 = 16;  // 16 bytes to write
        syscall::handle_syscall(&mut test_regs);
        
        uart::println("UART test completed successfully!");
    } else {
        // MMU not enabled - UART won't work
        // We'll just continue silently
    }
}

fn test_ipc() {
    // Create two test processes
    let dummy_entry = 0x1000;
    let stack_base = 0x2000;
    let stack_size = 0x1000;
    
    let _pid1 = SCHEDULER.create_process(dummy_entry, stack_base, stack_size);
    let pid2 = SCHEDULER.create_process(dummy_entry + 0x1000, stack_base + 0x2000, stack_size);
    
    // Test IPC syscall interface
    let mut test_regs = syscall::SyscallRegisters::new();
    
    // Simulate process 1 sending message to process 2
    test_regs.x0 = 5;  // ipc_send syscall number
    test_regs.x1 = pid2;  // receiver PID
    test_regs.x3 = 16;    // message size (16 bytes)
    test_regs.x4 = 1;     // message type
    syscall::handle_syscall(&mut test_regs);
    
    // Simulate process 2 receiving message
    test_regs.x0 = 6;  // ipc_receive syscall number
    test_regs.x2 = 256;  // buffer size
    test_regs.x3 = 0;    // any message type
    syscall::handle_syscall(&mut test_regs);
    
    // Test queue creation/destruction syscalls
    test_regs.x0 = 7;  // ipc_create_queue
    syscall::handle_syscall(&mut test_regs);
    
    test_regs.x0 = 8;  // ipc_destroy_queue
    syscall::handle_syscall(&mut test_regs);
    
    // If we get here without panicking, the IPC test passes
}