pub mod aarch64;

pub use aarch64::*;

pub fn halt() -> ! {
    aarch64::halt()
}

pub fn idle() -> ! {
    aarch64::idle()
}