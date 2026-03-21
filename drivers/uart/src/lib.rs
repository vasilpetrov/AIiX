#![no_std]

use embedded_hal::serial::{Read, Write};
use spin::Mutex;

const UART0_BASE: usize = 0x0900_0000;

pub struct Pl011Uart {
    base: usize,
}

impl Pl011Uart {
    pub const fn new(base: usize) -> Self {
        Self { base }
    }
    
    pub fn init(&mut self) {
        unsafe {
            let ptr = self.base as *mut u32;
            
            ptr.add(0).write_volatile(0x00);
            ptr.add(1).write_volatile(0x00);
            ptr.add(2).write_volatile(0x00);
            ptr.add(3).write_volatile(0x03);
            ptr.add(4).write_volatile(0x00);
            ptr.add(5).write_volatile(0x00);
        }
    }
    
    fn is_write_ready(&self) -> bool {
        unsafe {
            let ptr = self.base as *mut u32;
            ptr.add(5).read_volatile() & 0x20 != 0
        }
    }
    
    fn is_read_ready(&self) -> bool {
        unsafe {
            let ptr = self.base as *mut u32;
            ptr.add(5).read_volatile() & 0x01 != 0
        }
    }
}

impl Read<u8> for Pl011Uart {
    type Error = core::convert::Infallible;
    
    fn read(&mut self) -> nb::Result<u8, Self::Error> {
        if self.is_read_ready() {
            unsafe {
                let ptr = self.base as *mut u32;
                Ok(ptr.add(0).read_volatile() as u8)
            }
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
}

impl Write<u8> for Pl011Uart {
    type Error = core::convert::Infallible;
    
    fn write(&mut self, word: u8) -> nb::Result<(), Self::Error> {
        if self.is_write_ready() {
            unsafe {
                let ptr = self.base as *mut u32;
                ptr.add(0).write_volatile(word as u32);
            }
            Ok(())
        } else {
            Err(nb::Error::WouldBlock)
        }
    }
    
    fn flush(&mut self) -> nb::Result<(), Self::Error> {
        Ok(())
    }
}

static UART: Mutex<Option<Pl011Uart>> = Mutex::new(None);

pub fn init() {
    let mut uart = UART.lock();
    *uart = Some(Pl011Uart::new(UART0_BASE));
    uart.as_mut().unwrap().init();
    
    info!("PL011 UART driver initialized");
}

pub fn write_byte(byte: u8) {
    let mut uart = UART.lock();
    if let Some(ref mut u) = *uart {
        while u.write(byte).is_err() {}
    }
}

pub fn read_byte() -> Option<u8> {
    let mut uart = UART.lock();
    if let Some(ref mut u) = *uart {
        match u.read() {
            Ok(byte) => Some(byte),
            Err(nb::Error::WouldBlock) => None,
            Err(_) => None,
        }
    } else {
        None
    }
}

pub fn write_str(s: &str) {
    for byte in s.bytes() {
        write_byte(byte);
    }
}