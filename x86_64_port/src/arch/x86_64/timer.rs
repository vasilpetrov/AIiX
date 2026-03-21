//! Programmable Interval Timer (PIT) driver
//! Provides timing functions for system operations

use alloc::format;
use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

/// PIT ports
const PIT_CHANNEL0: u16 = 0x40;
const PIT_CHANNEL1: u16 = 0x41;
const PIT_CHANNEL2: u16 = 0x42;
const PIT_COMMAND: u16 = 0x43;

/// PIT command bits
const PIT_CHANNEL0_SELECT: u8 = 0x00;
const PIT_CHANNEL1_SELECT: u8 = 0x40;
const PIT_CHANNEL2_SELECT: u8 = 0x80;
const PIT_READBACK: u8 = 0xC0;

const PIT_LATCH_COUNT: u8 = 0x00;
const PIT_LOBYTE_ONLY: u8 = 0x10;
const PIT_HIBYTE_ONLY: u8 = 0x20;
const PIT_LOHIBYTE: u8 = 0x30;

const PIT_MODE0: u8 = 0x00; // Interrupt on terminal count
const PIT_MODE1: u8 = 0x02; // Hardware retriggerable one-shot
const PIT_MODE2: u8 = 0x04; // Rate generator
const PIT_MODE3: u8 = 0x06; // Square wave generator
const PIT_MODE4: u8 = 0x08; // Software triggered strobe
const PIT_MODE5: u8 = 0x0A; // Hardware triggered strobe

const PIT_BINARY: u8 = 0x00;
const PIT_BCD: u8 = 0x01;

/// PIT base frequency (Hz)
const PIT_BASE_FREQUENCY: u32 = 1_193_182;

/// Global tick counter
static TICKS: AtomicU64 = AtomicU64::new(0);

/// Initialize PIT for 100Hz interrupts (general purpose)
pub unsafe fn init_100hz() {
    // Disable interrupts
    core::arch::asm!("cli");

    // Calculate divisor for 100Hz
    let divisor = PIT_BASE_FREQUENCY / 100;

    // Configure PIT channel 0 for mode 3 (square wave generator)
    let command = PIT_CHANNEL0_SELECT | PIT_LOHIBYTE | PIT_MODE3 | PIT_BINARY;
    outb(PIT_COMMAND, command);

    // Send divisor
    outb(PIT_CHANNEL0, (divisor & 0xFF) as u8);
    outb(PIT_CHANNEL0, ((divisor >> 8) & 0xFF) as u8);

    // Re-enable interrupts
    core::arch::asm!("sti");
}

/// Initialize PIT for 1000Hz interrupts (high resolution)
pub unsafe fn init_1000hz() {
    // Disable interrupts
    core::arch::asm!("cli");

    // Calculate divisor for 1000Hz
    let divisor = PIT_BASE_FREQUENCY / 1000;

    // Configure PIT channel 0 for mode 3
    let command = PIT_CHANNEL0_SELECT | PIT_LOHIBYTE | PIT_MODE3 | PIT_BINARY;
    outb(PIT_COMMAND, command);

    // Send divisor
    outb(PIT_CHANNEL0, (divisor & 0xFF) as u8);
    outb(PIT_CHANNEL0, ((divisor >> 8) & 0xFF) as u8);

    // Re-enable interrupts
    core::arch::asm!("sti");
}

/// Sleep for specified milliseconds (busy wait)
pub fn sleep_ms(ms: u64) {
    let start = get_ticks();
    let target = start + ms;

    while get_ticks() < target {
        // Busy wait
        unsafe {
            // TODO: Fix x86_64 assembly syntax for cross-compilation
            // core::arch::asm!("pause");
        }
    }
}

/// Sleep for specified microseconds (busy wait)
pub fn sleep_us(us: u64) {
    // For microsecond precision, we need a higher resolution timer
    // This is a rough approximation
    let start = get_ticks_micro();
    let target = start + us;

    while get_ticks_micro() < target {
        unsafe {
            // TODO: Fix x86_64 assembly syntax for cross-compilation
            // core::arch::asm!("pause");
        }
    }
}

/// Get current tick count (milliseconds since init)
pub fn get_ticks() -> u64 {
    TICKS.load(Ordering::SeqCst)
}

/// Get current tick count in microseconds
pub fn get_ticks_micro() -> u64 {
    // Convert milliseconds to microseconds
    get_ticks() * 1000
}

/// Get current time in seconds
pub fn get_time() -> f64 {
    get_ticks() as f64 / 1000.0
}

/// Increment tick counter (called from interrupt handler)
pub fn tick() {
    TICKS.fetch_add(1, Ordering::SeqCst);
}

/// Wait for vertical retrace (for smooth graphics)
pub unsafe fn wait_vsync() {
    // Read VGA status register
    while (inb(0x3DA) & 0x08) == 0 {
        // Wait for vertical retrace to start
    }

    while (inb(0x3DA) & 0x08) != 0 {
        // Wait for vertical retrace to end
    }
}

/// Calibrate delay loop for precise timing
pub fn calibrate_delay() -> u64 {
    // Measure how many loops per millisecond
    let start = get_ticks_micro();
    let mut count = 0;

    while get_ticks_micro() - start < 1000 {
        // Simple loop
        unsafe {
            // TODO: Fix x86_64 assembly syntax for cross-compilation
            // core::arch::asm!("nop");
        }
        count += 1;
    }

    count / 1000 // Loops per millisecond
}

/// Get frames per second (if tracking frame times)
pub struct FpsCounter {
    frame_count: u64,
    last_time: u64,
    fps: f32,
}

impl FpsCounter {
    pub fn new() -> Self {
        FpsCounter {
            frame_count: 0,
            last_time: get_ticks(),
            fps: 0.0,
        }
    }

    pub fn tick(&mut self) {
        self.frame_count += 1;
        let current_time = get_ticks();
        let elapsed = current_time - self.last_time;

        if elapsed >= 1000 {
            // One second has passed
            self.fps = self.frame_count as f32 * 1000.0 / elapsed as f32;
            self.frame_count = 0;
            self.last_time = current_time;
        }
    }

    pub fn fps(&self) -> f32 {
        self.fps
    }
}

/// Helper: Output byte to port
unsafe fn outb(port: u16, value: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") value);
}

/// Helper: Input byte from port
unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    core::arch::asm!("in al, dx", out("al") value, in("dx") port);
    value
}

/// Test timer functions
pub fn test_timer() {
    use crate::arch::console;

    console::write_line("Timer test starting...");

    // Test sleep
    let start = get_ticks();
    sleep_ms(100);
    let elapsed = get_ticks() - start;

    console::write_str("Sleep test: ");
    console::write_str(&format!("{}", elapsed));
    console::write_line(" ms elapsed");

    console::write_line("Timer test complete");
}
