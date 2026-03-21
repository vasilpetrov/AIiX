#![no_std]

use embedded_hal::timer::{CountDown, Periodic};
use spin::Mutex;
use core::time::Duration;

pub struct ArmGenericTimer {
    frequency: u64,
}

impl ArmGenericTimer {
    pub fn new() -> Self {
        let frequency = unsafe {
            core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq);
            freq
        };
        
        Self { frequency }
    }
    
    pub fn set_interval(&self, interval: Duration) {
        let ticks = (interval.as_nanos() as u64 * self.frequency) / 1_000_000_000;
        
        unsafe {
            core::arch::asm!("msr cntp_tval_el0, {}", in(reg) ticks);
            core::arch::asm!("msr cntp_ctl_el0, {}", in(reg) 1u64);
        }
    }
    
    pub fn read_counter(&self) -> u64 {
        unsafe {
            core::arch::asm!("mrs {}, cntpct_el0", out(reg) cnt);
            cnt
        }
    }
    
    pub fn enable_interrupt(&self) {
        unsafe {
            core::arch::asm!("msr cntp_ctl_el0, {}", in(reg) 1u64);
        }
    }
    
    pub fn disable_interrupt(&self) {
        unsafe {
            core::arch::asm!("msr cntp_ctl_el0, {}", in(reg) 0u64);
        }
    }
}

impl CountDown for ArmGenericTimer {
    type Time = Duration;
    
    fn start<T>(&mut self, timeout: T)
    where
        T: Into<Self::Time>,
    {
        self.set_interval(timeout.into());
    }
    
    fn wait(&mut self) -> nb::Result<(), void::Void> {
        let current = self.read_counter();
        let target = current + (self.frequency / 1000);
        
        while self.read_counter() < target {}
        
        Ok(())
    }
}

impl Periodic for ArmGenericTimer {}

static TIMER: Mutex<Option<ArmGenericTimer>> = Mutex::new(None);

pub fn init() {
    let mut timer = TIMER.lock();
    *timer = Some(ArmGenericTimer::new());
    
    info!("ARM Generic Timer driver initialized");
}

pub fn set_interval(interval: Duration) {
    let mut timer = TIMER.lock();
    if let Some(ref t) = *timer {
        t.set_interval(interval);
    }
}

pub fn read_counter() -> u64 {
    let timer = TIMER.lock();
    if let Some(ref t) = *timer {
        t.read_counter()
    } else {
        0
    }
}

pub fn enable_interrupt() {
    let timer = TIMER.lock();
    if let Some(ref t) = *timer {
        t.enable_interrupt();
    }
}

pub fn disable_interrupt() {
    let timer = TIMER.lock();
    if let Some(ref t) = *timer {
        t.disable_interrupt();
    }
}