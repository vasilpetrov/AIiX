#![no_std]
#![no_main]

use uefi::prelude::*;
use uefi::table::boot::{AllocateType, MemoryType};

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

// Include the kernel binary (flat binary, not ELF)
const KERNEL_BINARY: &[u8] = include_bytes!("../kernel.flat");

/// UEFI entry point - bootloader that loads real AIiX kernel
#[entry]
fn efi_main(image_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    // Simple UEFI bootloader that loads the real AIiX kernel

    // Print initial message
    let _ = system_table
        .stdout()
        .output_string(cstr16!("=== AIiX UEFI Direct Boot ===\n"));
    let _ = system_table
        .stdout()
        .output_string(cstr16!("Loading AIiX kernel...\n"));

    // Allocate memory for kernel at 1MB (standard kernel load address)
    let kernel_addr = 0x100000u64;
    let pages = (KERNEL_BINARY.len() + 4095) / 4096;

    let _ = system_table
        .stdout()
        .output_string(cstr16!("Allocating memory at 1MB...\n"));

    match system_table.boot_services().allocate_pages(
        AllocateType::Address(kernel_addr),
        MemoryType::LOADER_CODE,
        pages,
    ) {
        Ok(_) => {
            let _ = system_table
                .stdout()
                .output_string(cstr16!("Memory allocated\n"));

            // Copy kernel binary
            unsafe {
                core::ptr::copy_nonoverlapping(
                    KERNEL_BINARY.as_ptr(),
                    kernel_addr as *mut u8,
                    KERNEL_BINARY.len(),
                );
            }

            let _ = system_table
                .stdout()
                .output_string(cstr16!("Kernel copied\n"));

            // Save UEFI parameters before exiting boot services
            let system_table_ptr = &system_table as *const _ as u64;
            let image_handle_ptr = image_handle.as_ptr() as u64;

            let _ = system_table
                .stdout()
                .output_string(cstr16!("Exiting boot services...\n"));

            // Exit boot services
            let (_st, _mm) = system_table.exit_boot_services(MemoryType::LOADER_DATA);

            // Jump to kernel entry point
            // Flat binary starts at load address, entry point is at beginning
            unsafe {
                // Create a function pointer to kernel entry
                // Use "C" ABI for x86_64 UEFI
                let kernel_entry: extern "C" fn(u64, u64) -> ! =
                    core::mem::transmute(kernel_addr as *const ());

                // Call kernel with saved UEFI parameters
                kernel_entry(image_handle_ptr, system_table_ptr);
            }

            // Should never reach here
            loop {}
        }
        Err(e) => {
            let _ = system_table
                .stdout()
                .output_string(cstr16!("Failed to allocate memory\n"));
            e.status()
        }
    }
}
