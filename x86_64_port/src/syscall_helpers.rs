//! Helper functions for syscall output

use crate::arch::x86_64::vga;
use alloc::format;
use alloc::string::ToString;

/// Print a debug message for syscalls
pub fn debug_print(msg: &str) {
    vga::print("[");
    vga::print(msg);
    vga::println("]");
}

/// Print with one parameter
pub fn debug_print1<T: ToString>(msg: &str, param1: T) {
    vga::print("[");
    vga::print(msg);
    vga::print(": ");
    vga::print(&param1.to_string());
    vga::println("]");
}

/// Print with two parameters
pub fn debug_print2<T1: ToString, T2: ToString>(msg: &str, param1: T1, param2: T2) {
    vga::print("[");
    vga::print(msg);
    vga::print(": ");
    vga::print(&param1.to_string());
    vga::print(", ");
    vga::print(&param2.to_string());
    vga::println("]");
}

/// Print with three parameters
pub fn debug_print3<T1: ToString, T2: ToString, T3: ToString>(
    msg: &str, 
    param1: T1, 
    param2: T2, 
    param3: T3
) {
    vga::print("[");
    vga::print(msg);
    vga::print(": ");
    vga::print(&param1.to_string());
    vga::print(", ");
    vga::print(&param2.to_string());
    vga::print(", ");
    vga::print(&param3.to_string());
    vga::println("]");
}

/// Print hex value
pub fn debug_print_hex(msg: &str, value: u64) {
    vga::print("[");
    vga::print(msg);
    vga::print(": ");
    vga::print(&format!("{:#x}", value));
    vga::println("]");
}