use core::fmt;

// QEMU virt machine UART base address
const UART_BASE: u64 = 0x0900_0000;

pub fn init() {
    // For QEMU's virt machine, the UART is already initialized
    // We just need to set up our write functions
    
    // Test by writing a character
    write_byte(b'X');
}

pub fn write_byte(byte: u8) {
    unsafe {
        // Write to the UART data register
        let ptr = UART_BASE as *mut u8;
        core::ptr::write_volatile(ptr, byte);
        
        // Simple delay - might help with timing
        for _ in 0..1000 {
            core::arch::asm!("nop");
        }
    }
}

pub fn write_str(s: &str) {
    for byte in s.bytes() {
        write_byte(byte);
    }
}

pub fn write_fmt(args: fmt::Arguments) -> fmt::Result {
    struct Writer;
    
    impl fmt::Write for Writer {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            write_str(s);
            Ok(())
        }
    }
    
    let mut writer = Writer;
    fmt::write(&mut writer, args)
}

// Simple logging macros
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::uart::write_fmt(format_args!($($arg)*)).unwrap()
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)*) => {
        $crate::print!("{}\n", format_args!($($arg)*))
    };
}