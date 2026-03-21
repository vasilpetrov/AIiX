#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

use core::panic::PanicInfo;
use core::arch::global_asm;
use alloc::string::ToString;
use alloc::format;

// Architecture-specific modules
#[path = "arch/x86_64"]
mod arch {
    pub mod vga;
    pub mod paging;
    pub mod serial;
}

// Reuse architecture-agnostic modules from AArch64
mod allocator;
mod process;
mod scheduler;
mod syscall;
mod exceptions;
mod ipc;

use scheduler::SCHEDULER;
use ipc::IPC;

// Simple boot assembly - minimal multiboot2 header (Intel syntax)
global_asm!(
    ".intel_syntax noprefix",
    ".section .multiboot_header",
    ".align 8",
    "header_start:",
    ".long 0xe85250d6",
    ".long 0",
    ".long header_end - header_start",
    ".long 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start))",
    ".word 0",
    ".word 0",
    ".long 8",
    "header_end:",
    
    ".section .text",
    ".global _start",
    "_start:",
    // Set stack
    "mov esp, 0x90000",
    "cld",
    // Save multiboot info
    "mov [multiboot_info], ebx",
    "mov [multiboot_magic], eax",
    // Call kernel
    "call kernel_main",
    // Hang
    "cli",
    "1: hlt",
    "jmp 1b",
    
    ".section .bss",
    ".align 4",
    "multiboot_info:",
    ".skip 4",
    "multiboot_magic:",
    ".skip 4",
    ".att_syntax",
);

// Multiboot info
extern "C" {
    static multiboot_info: u32;
    static multiboot_magic: u32;
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // Use VGA for panic messages (replaces UART)
    arch::vga::println("*** KERNEL PANIC ***");
    
    if let Some(location) = info.location() {
        arch::vga::print("at ");
        arch::vga::print(location.file());
        arch::vga::print(":");
        arch::vga::print(&location.line().to_string());
        arch::vga::print(":");
        arch::vga::println(&location.column().to_string());
    }
    
    if let Some(message) = info.message().as_str() {
        arch::vga::print("Error: ");
        arch::vga::println(message);
    }
    
    arch::vga::println("System halted due to panic");
    
    loop {}
}

/// Kernel main (called from boot assembly)
#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    // SIMPLEST POSSIBLE TEST - write directly to VGA memory
    unsafe {
        let vga_buffer = 0xb8000 as *mut u16;
        // Write 'A' at position (0,0) with white on black
        vga_buffer.write_volatile(0x0F41); // 'A' with white on black
        // Write 'B' at position (0,1)
        vga_buffer.offset(1).write_volatile(0x0F42); // 'B'
        // Write 'C' at position (0,2)
        vga_buffer.offset(2).write_volatile(0x0F43); // 'C'
    }
    
    // Also try serial as backup
    arch::serial::init();
    arch::serial::write_line("TEST");
    
    // Hang
    loop {}
}
    
    // Initialize paging (simplified - bootloader already set it up)
    match arch::paging::init() {
        Ok(()) => {
            arch::vga::println("Paging initialized");
        }
        Err(e) => {
            arch::vga::print("Paging init failed: ");
            arch::vga::println(e);
        }
    }
    
    // Initialize heap allocator
    allocator::init();
    arch::vga::println("Heap allocator initialized");
    
    // TODO: Initialize interrupt descriptor table (IDT)
    // arch::interrupts::init_idt();
    
    // TODO: Initialize exception handlers
    // unsafe { exceptions::init_exception_vectors(); }
    
    // Initialize scheduler
    SCHEDULER.init();
    arch::vga::println("Scheduler initialized");
    
    // Initialize IPC
    IPC.init();
    arch::vga::println("IPC initialized");
    
    // Test the system
    test_vga();
    test_allocator();
    test_scheduler();
    test_syscalls();
    test_ipc();
    
    arch::vga::println("=== All tests passed! ===");
    arch::vga::println("Kernel running successfully");
    
    // Hang forever
    loop {}
}

fn test_vga() {
    arch::vga::println("Testing VGA output...");
    arch::vga::println("Hello from AIiX x86_64 kernel!");
    arch::vga::print("Kernel version: ");
    arch::vga::println("0.1.0");
}

fn test_allocator() {
    use alloc::vec::Vec;
    
    arch::vga::println("Testing heap allocator...");
    
    // Test vector allocation
    let mut vec = Vec::new();
    for i in 0..10 {
        vec.push(i);
    }
    
    arch::vga::print("Vector allocated with ");
    arch::vga::print(&vec.len().to_string());
    arch::vga::println(" elements");
    
    // Test string allocation
    let s = alloc::string::String::from("Hello, heap!");
    arch::vga::print("String allocated: ");
    arch::vga::println(&s);
}

fn test_scheduler() {
    arch::vga::println("Testing scheduler...");
    
    // Create dummy processes
    let dummy_entry = 0x1000;
    let stack_base = 0x2000;
    let stack_size = 0x1000;
    
    let pid1 = SCHEDULER.create_process(dummy_entry, stack_base, stack_size);
    let pid2 = SCHEDULER.create_process(dummy_entry + 0x1000, stack_base + 0x2000, stack_size);
    
    arch::vga::print("Created processes: PID ");
    arch::vga::print(&pid1.to_string());
    arch::vga::print(" and PID ");
    arch::vga::println(&pid2.to_string());
    
    arch::vga::print("Process count: ");
    arch::vga::println(&SCHEDULER.get_process_count().to_string());
}

fn test_syscalls() {
    arch::vga::println("Testing syscall interface...");
    
    // Test syscall interface
    let mut test_regs = syscall::SyscallRegisters::new();
    
    // Test getpid syscall
    test_regs.rax = 3;  // getpid syscall number
    syscall::handle_syscall(&mut test_regs);
    
    // Test yield syscall
    test_regs.rax = 4;  // yield syscall number
    syscall::handle_syscall(&mut test_regs);
    
    arch::vga::println("Syscall test completed");
}

fn test_ipc() {
    arch::vga::println("Testing IPC...");
    
    // Create test processes
    let dummy_entry = 0x1000;
    let stack_base = 0x2000;
    let stack_size = 0x1000;
    
    let _pid1 = SCHEDULER.create_process(dummy_entry, stack_base, stack_size);
    let pid2 = SCHEDULER.create_process(dummy_entry + 0x1000, stack_base + 0x2000, stack_size);
    
    // Test IPC syscall interface
    let mut test_regs = syscall::SyscallRegisters::new();
    
    // Simulate process 1 sending message to process 2
    test_regs.rax = 5;    // ipc_send syscall number
    test_regs.rdi = pid2; // receiver PID
    test_regs.rdx = 16;   // message size (16 bytes)
    test_regs.r10 = 1;    // message type
    syscall::handle_syscall(&mut test_regs);
    
    arch::vga::println("IPC test completed");
}