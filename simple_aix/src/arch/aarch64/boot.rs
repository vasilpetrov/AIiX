use core::arch::global_asm;

global_asm!(
    ".section .text.boot",
    ".global _start",
    "_start:",
    "    mrs x0, mpidr_el1",
    "    and x0, x0, #0xFF",
    "    cbz x0, primary_cpu",
    "secondary_cpu:",
    "    wfe",
    "    b secondary_cpu",
    "primary_cpu:",
    "    ldr x0, =__bss_start",
    "    ldr x1, =__bss_end",
    "    sub x1, x1, x0",
    "    cbz x1, zero_bss_done",
    "zero_bss:",
    "    str xzr, [x0], #8",
    "    subs x1, x1, #8",
    "    b.gt zero_bss",
    "zero_bss_done:",
    "    ldr x0, =stack_top",
    "    mov sp, x0",
    "    bl rust_start",
    "    b .",
    ".section .bss",
    ".align 12",
    "stack_bottom:",
    "    .space 65536",
    "stack_top:"
);

extern "C" {
    static __bss_start: u8;
    static __bss_end: u8;
}

#[no_mangle]
pub extern "C" fn rust_start() -> ! {
    crate::arch::early_init();
    
    extern "Rust" {
        fn _start() -> !;
    }
    
    unsafe {
        _start();
    }
}