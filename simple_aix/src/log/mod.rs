use spin::Mutex;
use core::fmt;

static LOGGER: Mutex<Option<Logger>> = Mutex::new(None);

struct Logger;

impl fmt::Write for Logger {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        // Write to serial console
        for byte in s.bytes() {
            unsafe {
                core::arch::asm!(
                    "strb {0:w}, [{1}]",
                    in(reg) byte,
                    in(reg) 0x09000000u64, // QEMU virt UART address
                    options(nostack, nomem)
                );
            }
        }
        Ok(())
    }
}

pub fn init() {
    let mut logger = LOGGER.lock();
    *logger = Some(Logger);
    
    // Don't log here - logging isn't fully initialized yet
}

pub fn log(level: &str, args: fmt::Arguments) {
    if let Some(ref mut logger) = *LOGGER.lock() {
        let _ = fmt::write(logger, format_args!("[{}] {}\n", level, args));
    }
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        $crate::log::log("ERROR", format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        $crate::log::log("WARN", format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::log::log("INFO", format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        $crate::log::log("DEBUG", format_args!($($arg)*))
    };
}