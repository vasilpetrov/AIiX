use core::arch::global_asm;

global_asm!(include_str!("boot.S"));

extern "C" {
    static __bss_start: u8;
    static __bss_end: u8;
}

#[no_mangle]
pub extern "C" fn rust_start() -> ! {
    crate::kernel_main();
}