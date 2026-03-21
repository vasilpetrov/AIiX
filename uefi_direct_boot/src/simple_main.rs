#![no_std]
#![no_main]

use uefi::prelude::*;
use uefi::table::boot::{MemoryType, AllocateType};

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

/// UEFI entry point - minimal bootloader
#[entry]
fn efi_main(_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    // Simple UEFI bootloader that loads a test kernel
    
    // Create a simple test "kernel" in assembly
    // This is a minimal 64-bit kernel that writes to VGA memory
    let test_kernel = [
        // Write "UEFI BOOT" to VGA memory (0xb8000)
        0x48, 0xc7, 0xc0, 0x00, 0x80, 0x0b, 0x00, // mov rax, 0xb8000
        0x48, 0x89, 0xc7,                         // mov rdi, rax
        0xb8, 0x55, 0x0f, 0x00, 0x00,             // mov eax, 0x0f55 ; 'U' with white on black
        0x66, 0x89, 0x07,                         // mov [rdi], ax
        0xb8, 0x45, 0x0f, 0x00, 0x00,             // mov eax, 0x0f45 ; 'E'
        0x66, 0x89, 0x47, 0x02,                   // mov [rdi+2], ax
        0xb8, 0x46, 0x0f, 0x00, 0x00,             // mov eax, 0x0f46 ; 'F'
        0x66, 0x89, 0x47, 0x04,                   // mov [rdi+4], ax
        0xb8, 0x49, 0x0f, 0x00, 0x00,             // mov eax, 0x0f49 ; 'I'
        0x66, 0x89, 0x47, 0x06,                   // mov [rdi+6], ax
        0xb8, 0x20, 0x0f, 0x00, 0x00,             // mov eax, 0x0f20 ; space
        0x66, 0x89, 0x47, 0x08,                   // mov [rdi+8], ax
        0xb8, 0x42, 0x0f, 0x00, 0x00,             // mov eax, 0x0f42 ; 'B'
        0x66, 0x89, 0x47, 0x0a,                   // mov [rdi+10], ax
        0xb8, 0x4f, 0x0f, 0x00, 0x00,             // mov eax, 0x0f4f ; 'O'
        0x66, 0x89, 0x47, 0x0c,                   // mov [rdi+12], ax
        0xb8, 0x4f, 0x0f, 0x00, 0x00,             // mov eax, 0x0f4f ; 'O'
        0x66, 0x89, 0x47, 0x0e,                   // mov [rdi+14], ax
        0xb8, 0x54, 0x0f, 0x00, 0x00,             // mov eax, 0x0f54 ; 'T'
        0x66, 0x89, 0x47, 0x10,                   // mov [rdi+16], ax
        // Hang
        0xf4,                                     // hlt
        0xeb, 0xfe,                               // jmp $-2
    ];
    
    // Allocate memory for our test kernel at 1MB (standard kernel load address)
    let kernel_addr = 0x100000u64;
    let pages = (test_kernel.len() + 4095) / 4096;
    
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
            
            // Can't print after exiting boot services
            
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