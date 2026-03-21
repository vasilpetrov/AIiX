//! Console output for x86_64
//! Uses serial port for output (COM1)

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// Initialize console (serial port)
pub fn init() {
    super::serial::init();
}

/// Write a string to console
pub fn write_str(s: &str) {
    super::serial::write_str(s);
}

/// Write a string with newline to console
pub fn write_line(s: &str) {
    super::serial::write_line(s);
}

/// Write a byte to console
pub fn write_byte(byte: u8) {
    super::serial::write_byte(byte);
}

/// Read a byte from console (blocking)
pub fn read_byte() -> u8 {
    super::serial::read_byte()
}

/// Read a line from console (blocking, until newline)
pub fn read_line() -> String {
    super::serial::read_line()
}

/// Read a line with tab completion support
pub fn read_line_with_completion<F>(completion_callback: F) -> (String, bool)
where
    F: Fn(&str) -> Vec<String>,
{
    super::serial::read_line_with_completion(completion_callback)
}

/// Print formatted string
pub fn print_fmt(args: fmt::Arguments) {
    use fmt::Write;
    let mut s = alloc::string::String::new();
    let _ = s.write_fmt(args);
    write_str(&s);
}

/// Print a string
pub fn print(s: &str) {
    write_str(s);
}

/// Print a string with newline
pub fn println(s: &str) {
    write_line(s);
}
