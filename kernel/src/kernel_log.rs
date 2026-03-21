use core::fmt;
use crate::arch::aarch64::putchar;

struct Logger;

impl log::Log for Logger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }
    
    fn log(&self, record: &log::Record) {
        let level = match record.level() {
            log::Level::Error => "ERROR",
            log::Level::Warn => "WARN",
            log::Level::Info => "INFO",
            log::Level::Debug => "DEBUG",
            log::Level::Trace => "TRACE",
        };
        
        let mut buf = [0u8; 256];
        let mut writer = Writer::new(&mut buf);
        
        let _ = fmt::write(&mut writer, format_args!("[{}] {}: {}\n", level, record.target(), record.args()));
        
        for byte in writer.as_slice() {
            putchar(*byte);
        }
    }
    
    fn flush(&self) {}
}

struct Writer<'a> {
    buffer: &'a mut [u8],
    position: usize,
}

impl<'a> Writer<'a> {
    fn new(buffer: &'a mut [u8]) -> Self {
        Self {
            buffer,
            position: 0,
        }
    }
    
    fn as_slice(&self) -> &[u8] {
        &self.buffer[..self.position]
    }
}

impl<'a> fmt::Write for Writer<'a> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let remaining = self.buffer.len() - self.position;
        
        if bytes.len() > remaining {
            return Err(fmt::Error);
        }
        
        self.buffer[self.position..self.position + bytes.len()].copy_from_slice(bytes);
        self.position += bytes.len();
        
        Ok(())
    }
}

static LOGGER: Logger = Logger;

pub fn init() {
    log::set_logger(&LOGGER).unwrap();
    log::set_max_level(log::LevelFilter::Trace);
    
    info!("Logger initialized");
}