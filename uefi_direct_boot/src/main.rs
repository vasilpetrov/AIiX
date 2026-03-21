#![no_std]
#![no_main]
#![feature(abi_efiapi)]

use uefi::prelude::*;
use uefi::table::boot::{MemoryType, AllocateType};
use log::{info, error};

/// UEFI entry point
#[entry]
fn efi_main(_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    // Initialize UEFI services
    if let Err(e) = uefi_services::init(&mut system_table) {
        error!("Failed to init UEFI services: {:?}", e);
        return e.status();
    }
    
    info!("=== AIiX UEFI Bootloader ===");
    info!("Direct kernel boot");
    
    // Load kernel (for now, we'll embed a simple test kernel)
    info!("Loading test kernel...");
    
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
    
    info!("Allocating kernel memory at 0x{:x} ({} pages)", kernel_addr, pages);
    
    match system_table.boot_services().allocate_pages(
        AllocateType::Address(kernel_addr),
        MemoryType::LOADER_CODE,
        pages,
    ) {
        Ok(_) => {
            info!("Memory allocated successfully");
            
            // Copy kernel code
            unsafe {
                core::ptr::copy_nonoverlapping(
                    test_kernel.as_ptr(),
                    kernel_addr as *mut u8,
                    test_kernel.len()
                );
            }
            
            info!("Kernel copied to memory");
            
            // Get memory map before exiting boot services
            let memory_map_size = system_table.boot_services().memory_map_size();
            info!("Memory map size: {} entries", 
                  memory_map_size.map_size / memory_map_size.entry_size);
            
            // Exit boot services
            info!("Exiting boot services...");
            let (_st, _mm) = system_table.exit_boot_services(MemoryType::LOADER_DATA);
            info!("Boot services exited");
            
            // Jump to kernel
            info!("Jumping to kernel at 0x{:x}", kernel_addr);
            
            unsafe {
                // Create a function pointer to our kernel
                let kernel_entry: extern "sysv64" fn() -> ! = 
                    core::mem::transmute(kernel_addr as *const ());
                
                // Call the kernel
                kernel_entry();
            }
            
            // Should never reach here
            error!("Kernel returned!");
            Status::ABORTED
        }
        Err(e) => {
            error!("Failed to allocate kernel memory: {:?}", e);
            e.status()
        }
    }
}