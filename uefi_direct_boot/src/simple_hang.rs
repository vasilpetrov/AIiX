#![no_std]
#![no_main]

use uefi::prelude::*;
use uefi::table::boot::{MemoryType, AllocateType};

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

/// UEFI entry point - minimal bootloader with hanging kernel
#[entry]
fn efi_main(_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    // Simple UEFI bootloader that loads a test kernel that just hangs
    
    // Create a simple test "kernel" in assembly that just hangs
    let test_kernel = [
        // Infinite loop
        0xeb, 0xfe,                               // jmp $-2 (infinite loop)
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