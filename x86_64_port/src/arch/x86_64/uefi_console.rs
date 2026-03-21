//! UEFI console output for x86_64
//! Uses UEFI System Table for output in UEFI environment

use core::fmt;
use core::ptr;

// UEFI System Table structure (simplified)
#[repr(C)]
struct EfiSystemTable {
    _hdr: [u64; 2],
    firmware_vendor: u64,
    firmware_revision: u32,
    _pad: u32,
    console_in_handle: u64,
    con_in: u64,
    console_out_handle: u64,
    con_out: u64,
    standard_error_handle: u64,
    std_err: u64,
    // ... rest of the table
}

// UEFI Simple Text Output Protocol (simplified)
#[repr(C)]
struct EfiSimpleTextOutputProtocol {
    _reset: u64,
    output_string: u64,
    // ... rest of the protocol
}

/// Initialize UEFI console
pub fn init() {
    // Nothing to initialize for UEFI console
}

/// Write a string to UEFI console
pub fn write_str(s: &str) {
    unsafe {
        let system_table_ptr = crate::UEFI_SYSTEM_TABLE as *const EfiSystemTable;
        if system_table_ptr.is_null() {
            return;
        }

        let system_table = &*system_table_ptr;
        let con_out = system_table.con_out as *const EfiSimpleTextOutputProtocol;
        if con_out.is_null() {
            return;
        }

        // Convert string to UTF-16
        let mut utf16_buf = [0u16; 256];
        let mut i = 0;
        for c in s.chars() {
            if i >= utf16_buf.len() - 1 {
                break;
            }
            utf16_buf[i] = c as u16;
            i += 1;
        }
        utf16_buf[i] = 0; // Null terminator

        // Call UEFI OutputString function
        let output_string_fn: extern "efiapi" fn(
            *const EfiSimpleTextOutputProtocol,
            *const u16,
        ) -> u64 = core::mem::transmute((*con_out).output_string);
        output_string_fn(con_out, utf16_buf.as_ptr());
    }
}

/// Write a string with newline to UEFI console
pub fn write_line(s: &str) {
    write_str(s);
    write_str("\r\n");
}

/// Write a byte to UEFI console
pub fn write_byte(byte: u8) {
    // Create a byte array and convert to string slice
    let byte_array = [byte];
    let str_slice = unsafe { core::str::from_utf8_unchecked(&byte_array) };
    write_str(str_slice);
}

/// Read a byte from console (not implemented for UEFI)
pub fn read_byte() -> u8 {
    0
}

/// Read a line from console (not implemented for UEFI)
pub fn read_line() -> alloc::string::String {
    alloc::string::String::new()
}

/// Read a line with tab completion support (not implemented for UEFI)
pub fn read_line_with_completion<F>(_completion_callback: F) -> (alloc::string::String, bool)
where
    F: Fn(&str) -> alloc::vec::Vec<alloc::string::String>,
{
    (alloc::string::String::new(), false)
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
