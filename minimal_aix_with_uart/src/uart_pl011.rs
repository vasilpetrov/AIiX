use core::fmt;

// PL011 UART registers for QEMU virt machine
const UART_BASE: u64 = 0x0900_0000;

// Register offsets
const UART_DR: u64 = 0x00;    // Data register
const UART_FR: u64 = 0x18;    // Flag register
const UART_IBRD: u64 = 0x24;  // Integer baud rate divisor
const UART_FBRD: u64 = 0x28;  // Fractional baud rate divisor
const UART_LCR_H: u64 = 0x2C; // Line control register
const UART_CR: u64 = 0x30;    // Control register

// Flag register bits
const FR_TXFF: u32 = 1 << 5;  // Transmit FIFO full
const FR_RXFE: u32 = 1 << 4;  // Receive FIFO empty

pub fn init() {
    unsafe {
        let base = UART_BASE as *mut u32;
        
        // Disable UART
        base.add(UART_CR as usize / 4).write_volatile(0);
        
        // Set baud rate to 115200
        // For 48MHz clock (QEMU virt default), divisor = 48_000_000 / (16 * 115200) = 26
        base.add(UART_IBRD as usize / 4).write_volatile(26);
        base.add(UART_FBRD as usize / 4).write_volatile(0);
        
        // Set line control: 8 bits, no parity, 1 stop bit
        base.add(UART_LCR_H as usize / 4).write_volatile(0x70);
        
        // Enable UART, TX, and RX
        base.add(UART_CR as usize / 4).write_volatile(0x301);
    }
    
    // Test by writing a character
    write_byte(b'!');
}

fn is_transmit_full() -> bool {
    unsafe {
        let base = UART_BASE as *mut u32;
        let fr = base.add(UART_FR as usize / 4).read_volatile();
        (fr & FR_TXFF) != 0
    }
}

pub fn write_byte(byte: u8) {
    // Wait for transmit FIFO to not be full
    while is_transmit_full() {
        // Spin
    }
    
    unsafe {
        let base = UART_BASE as *mut u32;
        base.add(UART_DR as usize / 4).write_volatile(byte as u32);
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
        $crate::uart_pl011::write_fmt(format_args!($($arg)*)).unwrap()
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