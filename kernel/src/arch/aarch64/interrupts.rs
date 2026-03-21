use cortex_a::registers::*;
use tock_registers::interfaces::{Readable, Writeable};
use core::arch::global_asm;

use super::rpi4_memory;

// GICv2 register offsets
const GICD_CTLR: usize = 0x000;      // Distributor Control Register
const GICD_TYPER: usize = 0x004;     // Interrupt Controller Type Register
const GICD_ISENABLER: usize = 0x100; // Interrupt Set-Enable Registers
const GICD_ICENABLER: usize = 0x180; // Interrupt Clear-Enable Registers
const GICD_ISPENDR: usize = 0x200;   // Interrupt Set-Pending Registers
const GICD_ICPENDR: usize = 0x280;   // Interrupt Clear-Pending Registers
const GICD_IPRIORITYR: usize = 0x400; // Interrupt Priority Registers
const GICD_ITARGETSR: usize = 0x800; // Interrupt Processor Targets Registers
const GICD_ICFGR: usize = 0xC00;     // Interrupt Configuration Registers

const GICC_CTLR: usize = 0x000;      // CPU Interface Control Register
const GICC_PMR: usize = 0x004;       // Interrupt Priority Mask Register
const GICC_BPR: usize = 0x008;       // Binary Point Register
const GICC_IAR: usize = 0x00C;       // Interrupt Acknowledge Register
const GICC_EOIR: usize = 0x010;      // End of Interrupt Register
const GICC_RPR: usize = 0x014;       // Running Priority Register
const GICC_HPIR: usize = 0x018;      // Highest Pending Interrupt Register

#[repr(u32)]
#[derive(Debug, Clone, Copy)]
pub enum Interrupt {
    Timer = 27,
    Pl011Uart = 153, // Raspberry Pi 4 PL011 UART interrupt
    Unknown = 0xFFFF,
}

pub struct GicV2 {
    gicd_base: *mut u32,
    gicc_base: *mut u32,
}

impl GicV2 {
    pub fn new() -> Self {
        Self {
            gicd_base: rpi4_memory::GICD_BASE as *mut u32,
            gicc_base: rpi4_memory::GICC_BASE as *mut u32,
        }
    }
    
    pub fn init(&self) {
        unsafe {
            // Initialize Distributor
            // Disable distributor
            self.gicd_base.add(GICD_CTLR / 4).write_volatile(0);
            
            // Set all interrupts to target CPU0
            for i in 0..32 {
                self.gicd_base.add(GICD_ITARGETSR / 4 + i).write_volatile(0x01010101);
            }
            
            // Set all interrupts to level-sensitive
            for i in 0..16 {
                self.gicd_base.add(GICD_ICFGR / 4 + i).write_volatile(0);
            }
            
            // Set all interrupts to lowest priority
            for i in 0..32 {
                self.gicd_base.add(GICD_IPRIORITYR / 4 + i).write_volatile(0xFFFFFFFF);
            }
            
            // Clear all pending interrupts
            for i in 0..32 {
                self.gicd_base.add(GICD_ICPENDR / 4 + i).write_volatile(0xFFFFFFFF);
            }
            
            // Enable distributor
            self.gicd_base.add(GICD_CTLR / 4).write_volatile(1);
            
            // Initialize CPU Interface
            // Set priority mask to allow all interrupts
            self.gicc_base.add(GICC_PMR / 4).write_volatile(0xFF);
            
            // Set binary point to 0 (no grouping)
            self.gicc_base.add(GICC_BPR / 4).write_volatile(0);
            
            // Enable CPU interface
            self.gicc_base.add(GICC_CTLR / 4).write_volatile(1);
            
            info!("GICv2 initialized (GICD: 0x{:x}, GICC: 0x{:x})", 
                  rpi4_memory::GICD_BASE, rpi4_memory::GICC_BASE);
        }
    }
    
    pub fn enable_interrupt(&self, irq: Interrupt) {
        let irq_num = irq as u32;
        unsafe {
            let reg = GICD_ISENABLER / 4 + (irq_num / 32) as usize;
            let bit = irq_num % 32;
            self.gicd_base.add(reg).write_volatile(1 << bit);
        }
    }
    
    pub fn disable_interrupt(&self, irq: Interrupt) {
        let irq_num = irq as u32;
        unsafe {
            let reg = GICD_ICENABLER / 4 + (irq_num / 32) as usize;
            let bit = irq_num % 32;
            self.gicd_base.add(reg).write_volatile(1 << bit);
        }
    }
    
    pub fn acknowledge(&self) -> Interrupt {
        unsafe {
            let iar = self.gicc_base.add(GICC_IAR / 4).read_volatile();
            let irq_num = iar & 0x3FF;
            
            match irq_num {
                27 => Interrupt::Timer,
                153 => Interrupt::Pl011Uart,
                _ => Interrupt::Unknown,
            }
        }
    }
    
    pub fn complete(&self, irq: Interrupt) {
        unsafe {
            self.gicc_base.add(GICC_EOIR / 4).write_volatile(irq as u32);
        }
    }
    
    pub fn set_priority(&self, irq: Interrupt, priority: u8) {
        let irq_num = irq as u32;
        unsafe {
            let reg = GICD_IPRIORITYR / 4 + (irq_num / 4) as usize;
            let shift = (irq_num % 4) * 8;
            let mut current = self.gicd_base.add(reg).read_volatile();
            current &= !(0xFF << shift);
            current |= (priority as u32) << shift;
            self.gicd_base.add(reg).write_volatile(current);
        }
    }
}

static mut GIC: Option<GicV2> = None;

global_asm!(
    ".section .text",
    ".global irq_handler",
    "irq_handler:",
    "    stp x29, x30, [sp, #-16]!",
    "    stp x27, x28, [sp, #-16]!",
    "    stp x25, x26, [sp, #-16]!",
    "    stp x23, x24, [sp, #-16]!",
    "    stp x21, x22, [sp, #-16]!",
    "    stp x19, x20, [sp, #-16]!",
    "    stp x17, x18, [sp, #-16]!",
    "    stp x15, x16, [sp, #-16]!",
    "    stp x13, x14, [sp, #-16]!",
    "    stp x11, x12, [sp, #-16]!",
    "    stp x9, x10, [sp, #-16]!",
    "    stp x7, x8, [sp, #-16]!",
    "    stp x5, x6, [sp, #-16]!",
    "    stp x3, x4, [sp, #-16]!",
    "    stp x1, x2, [sp, #-16]!",
    "    str x0, [sp, #-8]!",
    "    mrs x0, sp_el0",
    "    str x0, [sp, #-8]!",
    "    mrs x0, elr_el1",
    "    str x0, [sp, #-8]!",
    "    mrs x0, spsr_el1",
    "    str x0, [sp, #-8]!",
    "    bl rust_irq_handler",
    "    ldr x0, [sp], #8",
    "    msr spsr_el1, x0",
    "    ldr x0, [sp], #8",
    "    msr elr_el1, x0",
    "    ldr x0, [sp], #8",
    "    msr sp_el0, x0",
    "    ldr x0, [sp], #8",
    "    ldp x1, x2, [sp], #16",
    "    ldp x3, x4, [sp], #16",
    "    ldp x5, x6, [sp], #16",
    "    ldp x7, x8, [sp], #16",
    "    ldp x9, x10, [sp], #16",
    "    ldp x11, x12, [sp], #16",
    "    ldp x13, x14, [sp], #16",
    "    ldp x15, x16, [sp], #16",
    "    ldp x17, x18, [sp], #16",
    "    ldp x19, x20, [sp], #16",
    "    ldp x21, x22, [sp], #16",
    "    ldp x23, x24, [sp], #16",
    "    ldp x25, x26, [sp], #16",
    "    ldp x27, x28, [sp], #16",
    "    ldp x29, x30, [sp], #16",
    "    eret"
);

#[no_mangle]
pub extern "C" fn rust_irq_handler() {
    unsafe {
        if let Some(gic) = &GIC {
            let irq = gic.acknowledge();
            
            match irq {
                Interrupt::Timer => {
                    timer_handler();
                }
                Interrupt::Pl011Uart => {
                    pl011_uart_handler();
                }
                Interrupt::Unknown => {
                    warn!("Unknown interrupt received");
                }
            }
            
            gic.complete(irq);
        } else {
            error!("GIC not initialized in interrupt handler!");
        }
    }
}

fn timer_handler() {
    static mut TICKS: u64 = 0;
    
    unsafe {
        TICKS += 1;
        
        if TICKS % 1000 == 0 {
            info!("Timer tick: {}", TICKS);
        }
    }
    
    unsafe {
        let cntp_ctl = core::arch::asm!("mrs {}, cntp_ctl_el0", out(reg) _);
        let cntp_tval = 0x3B9ACA00u64;
        core::arch::asm!("msr cntp_tval_el0, {}", in(reg) cntp_tval);
    }
}

fn pl011_uart_handler() {
    if let Some(byte) = crate::arch::aarch64::getchar() {
        info!("PL011 UART received: 0x{:02x} ('{}')", byte, byte as char);
    }
}

pub fn init() {
    unsafe {
        GIC = Some(GicV2::new());
        if let Some(gic) = &GIC {
            gic.init();
            
            // Set priorities
            gic.set_priority(Interrupt::Timer, 0x80); // Medium priority
            gic.set_priority(Interrupt::Pl011Uart, 0x40); // Higher priority
            
            // Enable interrupts
            gic.enable_interrupt(Interrupt::Timer);
            gic.enable_interrupt(Interrupt::Pl011Uart);
        }
    }
    
    // Configure ARM Generic Timer
    unsafe {
        let cntfrq = core::arch::asm!("mrs {}, cntfrq_el0", out(reg) cntfrq);
        let interval = cntfrq / 100; // 10ms intervals
        
        core::arch::asm!("msr cntp_tval_el0, {}", in(reg) interval);
        core::arch::asm!("msr cntp_ctl_el0, {}", in(reg) 1u64);
    }
    
    // Enable interrupts
    unsafe {
        DAIF.write(DAIF::A::Unmasked + DAIF::I::Unmasked + DAIF::F::Unmasked);
    }
    
    info!("GICv2 interrupts enabled");
}