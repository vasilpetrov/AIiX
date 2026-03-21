//! Serial port driver for x86_64 (COM1)
//! Used for early debugging output

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const COM1: u16 = 0x3F8;

/// Write to an I/O port
unsafe fn write_port(port: u16, value: u8) {
    core::arch::asm!(
        "out dx, al",
        in("dx") port,
        in("al") value,
        options(nostack, nomem)
    );
}

/// Read from an I/O port
unsafe fn read_port(port: u16) -> u8 {
    let value: u8;
    core::arch::asm!(
        "in al, dx",
        out("al") value,
        in("dx") port,
        options(nostack, nomem)
    );
    value
}

/// Initialize COM1 serial port (simplified)
pub fn init() {
    // Simple initialization - just enough for QEMU
    unsafe {
        // Disable interrupts
        write_port(COM1 + 1, 0x00);

        // Enable DLAB
        write_port(COM1 + 3, 0x80);

        // Set baud rate divisor
        write_port(COM1 + 0, 0x03); // 38400 baud
        write_port(COM1 + 1, 0x00);

        // 8 bits, no parity, one stop bit
        write_port(COM1 + 3, 0x03);

        // Enable FIFO
        write_port(COM1 + 2, 0xC7);

        // Enable modem control
        write_port(COM1 + 4, 0x0B);
    }
}

/// Write a byte to COM1
pub fn write_byte(byte: u8) {
    unsafe {
        // Don't wait, just write
        write_port(COM1 + 0, byte);
    }
}

/// Write a string to COM1
pub fn write_str(s: &str) {
    for byte in s.bytes() {
        write_byte(byte);
    }
}

/// Write a string with newline to COM1
pub fn write_line(s: &str) {
    write_str(s);
    write_byte(b'\n');
}

/// Read a byte from COM1 (blocking)
pub fn read_byte() -> u8 {
    unsafe {
        // Wait for data ready
        // Add timeout to prevent hanging forever
        let mut timeout = 100000;
        while (read_port(COM1 + 5) & 0x01) == 0 {
            timeout -= 1;
            if timeout == 0 {
                // Timeout - return 0 (null byte)
                return 0;
            }
        }

        read_port(COM1 + 0)
    }
}

/// Read a line from COM1 (blocking, until newline)
/// Returns (line, was_tab_completion_used)
pub fn read_line_with_completion<F>(completion_callback: F) -> (String, bool)
where
    F: Fn(&str) -> Vec<String>,
{
    let mut buffer = String::new();
    let mut last_was_tab = false;
    let mut tab_count = 0;

    loop {
        let byte = read_byte();

        if byte == b'\n' || byte == b'\r' {
            // Echo newline when Enter is pressed
            write_byte(b'\n');
            break;
        }

        // Handle tab key (ASCII 9)
        if byte == 0x09 {
            tab_count += 1;
            last_was_tab = true;

            // Get completions
            let completions = completion_callback(&buffer);

            if completions.is_empty() {
                // No completions, just beep or do nothing
                write_byte(0x07); // Bell character
            } else if completions.len() == 1 {
                // Single completion - complete it
                let completion = &completions[0];
                // Calculate how much to add
                let to_add = if buffer.is_empty() {
                    completion.clone()
                } else {
                    // Find common prefix
                    completion.chars().skip(buffer.len()).collect()
                };

                if !to_add.is_empty() {
                    buffer.push_str(&to_add);
                    write_str(&to_add);
                }
            } else {
                // Multiple completions
                if tab_count == 2 {
                    // Double tab - show all completions
                    write_byte(b'\n');
                    write_str("Available commands:\n");
                    for cmd in &completions {
                        write_str(&format!("  {}\n", cmd));
                    }
                    // Show prompt again
                    write_str(&buffer);
                    tab_count = 0;
                } else {
                    // Single tab - find common prefix
                    let common_prefix = find_common_prefix(&completions);
                    if !common_prefix.is_empty() && common_prefix.len() > buffer.len() {
                        let to_add = common_prefix.chars().skip(buffer.len()).collect::<String>();
                        buffer.push_str(&to_add);
                        write_str(&to_add);
                    }
                }
            }
        } else {
            // Reset tab state if any other key is pressed
            if last_was_tab && byte != 0x09 {
                tab_count = 0;
            }
            last_was_tab = false;

            // Handle backspace
            if byte == 0x08 || byte == 0x7F {
                if !buffer.is_empty() {
                    buffer.pop();
                    // Echo backspace
                    write_byte(0x08);
                    write_byte(b' ');
                    write_byte(0x08);
                }
            } else if byte >= 0x20 && byte <= 0x7E {
                // Printable ASCII
                buffer.push(byte as char);
                // Echo character
                write_byte(byte);
            }
        }
    }

    (buffer, last_was_tab)
}

/// Read a line from COM1 (blocking, until newline) - simple version
pub fn read_line() -> String {
    read_line_with_completion(|_| Vec::new()).0
}

/// Find common prefix among strings
fn find_common_prefix(strings: &[String]) -> String {
    if strings.is_empty() {
        return String::new();
    }

    let first = &strings[0];
    let mut prefix = String::new();

    for (i, ch) in first.chars().enumerate() {
        for s in strings.iter().skip(1) {
            if let Some(other_ch) = s.chars().nth(i) {
                if other_ch != ch {
                    return prefix;
                }
            } else {
                return prefix;
            }
        }
        prefix.push(ch);
    }

    prefix
}
