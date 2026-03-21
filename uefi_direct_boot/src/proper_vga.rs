#![no_std]
#![no_main]

use uefi::prelude::*;
use uefi::table::boot::{MemoryType, AllocateType};

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

/// UEFI entry point - bootloader with proper 64-bit VGA kernel
#[entry]
fn efi_main(_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    // Simple UEFI bootloader that loads a proper 64-bit kernel
    
    // Create a proper 64-bit kernel that writes to VGA
    // This kernel:
    // 1. Sets up a minimal stack
    // 2. Writes "UEFI BOOT" to VGA memory
    // 3. Hangs in infinite loop
    let test_kernel = [
        // Entry point - setup minimal stack
        0x48, 0x8d, 0x25, 0x00, 0x10, 0x00, 0x00, // lea rsp, [rel $ + 0x1000] (stack at kernel + 0x1000)
        
        // Write to VGA memory at 0xb8000
        0x48, 0xc7, 0xc0, 0x00, 0x80, 0x0b, 0x00, // mov rax, 0xb8000
        0x48, 0x89, 0xc7,                         // mov rdi, rax
        
        // Write "U" (0x55) with white on black (0x0f)
        0x66, 0xc7, 0x07, 0x55, 0x0f,             // mov word [rdi], 0x0f55
        
        // Write "E" (0x45)
        0x66, 0xc7, 0x47, 0x02, 0x45, 0x0f,       // mov word [rdi+2], 0x0f45
        
        // Write "F" (0x46)
        0x66, 0xc7, 0x47, 0x04, 0x46, 0x0f,       // mov word [rdi+4], 0x0f46
        
        // Write "I" (0x49)
        0x66, 0xc7, 0x47, 0x06, 0x49, 0x0f,       // mov word [rdi+6], 0x0f49
        
        // Write space (0x20)
        0x66, 0xc7, 0x47, 0x08, 0x20, 0x0f,       // mov word [rdi+8], 0x0f20
        
        // Write "B" (0x42)
        0x66, 0xc7, 0x47, 0x0a, 0x42, 0x0f,       // mov word [rdi+10], 0x0f42
        
        // Write "O" (0x4f)
        0x66, 0xc7, 0x47, 0x0c, 0x4f, 0x0f,       // mov word [rdi+12], 0x0f4f
        
        // Write "O" (0x4f)
        0x66, 0xc7, 0x47, 0x0e, 0x4f, 0x0f,       // mov word [rdi+14], 0x0f4f
        
        // Write "T" (0x54)
        0x66, 0xc7, 0x47, 0x10, 0x54, 0x0f,       // mov word [rdi+16], 0x0f54
        
        // Infinite loop
        0xeb, 0xfe,                               // jmp $-2 (infinite loop)
    ];
    
    // Allocate memory for our test kernel at 1MB (standard kernel load address)
    let kernel_addr = 0x100000u64;
    let pages = (test_kernel.len() + 4095 + 0x1000) / 4096; // Extra page for stack
    
    // Print initial message
    let _ = system_table.stdout().output_string(cstr16!("=== AIiX UEFI Direct Boot ===\n"));
    let _ = system_table.stdout().output_string(cstr16!("Allocating memory at 1MB...\n"));
    
    match system_table.boot_services().allocate_pages(
        AllocateType::Address(kernel_addr),
        MemoryType::LOADER_CODE,
        pages,
    ) {
        Ok(_) => {
            let _ = system_table.stdout().output_string(cstr16!("Memory allocated\n"));
            
            // Copy kernel code
            unsafe {
                core::ptr::copy_nonoverlapping(
                    test_kernel.as_ptr(),
                    kernel_addr as *mut u8,
                    test_kernel.len()
                );
            }
            
            let _ = system_table.stdout().output_string(cstr16!("Kernel copied\n"));
            let _ = system_table.stdout().output_string(cstr16!("Exiting boot services...\n"));
            
            // Exit boot services
            let (_st, _mm) = system_table.exit_boot_services(MemoryType::LOADER_DATA);
            
            // Jump to kernel
            unsafe {
                // Create a function pointer to our kernel
                let kernel_entry: extern "sysv64" fn() -> ! = 
                    core::mem::transmute(kernel_addr as *const ());
                
                // Call the kernel
                kernel_entry();
            }
            
            // Should never reach here
            loop {}
        }
        Err(e) => {
            let _ = system_table.stdout().output_string(cstr16!("Failed to allocate memory\n"));
            e.status()
        }
    }
}