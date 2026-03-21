#[cfg(target_arch = "aarch64")]
pub mod aarch64;

#[cfg(target_arch = "aarch64")]
pub use aarch64::*;

pub fn early_init() {
    #[cfg(target_arch = "aarch64")]
    aarch64::early_init();
}

pub fn halt() -> ! {
    #[cfg(target_arch = "aarch64")]
    aarch64::halt();
    
    loop {
        unsafe {
            core::arch::asm!("wfe");
        }
    }
}

pub fn idle() -> ! {
    loop {
        unsafe {
            core::arch::asm!("wfi");
        }
    }
}