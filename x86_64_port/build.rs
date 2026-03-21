use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    // Tell Cargo to rerun this script if the linker script changes
    println!("cargo:rerun-if-changed=linker.ld");

    // Generate a linker script with the correct memory layout
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let linker_script = out_dir.join("linker.ld");

    let mut f = File::create(&linker_script).unwrap();

    // x86_64 linker script for kernel
    f.write_all(
        b"
OUTPUT_FORMAT(\"elf64-x86-64\")
OUTPUT_ARCH(i386:x86-64)
ENTRY(_start)

SECTIONS
{
    . = 0x100000; /* 1MB - conventional load address for x86 kernels */
    
    .text : {
        *(.multiboot_header)
        *(.text .text.*)
    }
    
    .rodata : {
        *(.rodata .rodata.*)
    }
    
    .data : {
        *(.data .data.*)
    }
    
    .bss : {
        *(COMMON)
        *(.bss .bss.*)
    }
    
    /DISCARD/ : {
        *(.comment)
        *(.note.*)
        *(.eh_frame)
    }
}
",
    )
    .unwrap();

    // Tell Cargo to use our linker script
    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rustc-link-arg=-Tlinker.ld");
}
