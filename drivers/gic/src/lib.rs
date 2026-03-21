#![no_std]

use spin::Mutex;

const GICD_BASE: usize = 0x0800_0000;
const GICC_BASE: usize = 0x0801_0000;

pub struct GicV2 {
    distributor_base: usize,
    cpu_interface_base: usize,
}

impl GicV2 {
    pub fn new(distributor_base: usize, cpu_interface_base: usize) -> Self {
        Self {
            distributor_base,
            cpu_interface_base,
        }
    }
    
    pub fn init(&self) {
        unsafe {
            let gicd = self.distributor_base as *mut u32;
            let gicc = self.cpu_interface_base as *mut u32;
            
            gicd.add(0).write_volatile(0x1);
            
            for i in 0..32 {
                gicd.add(0x80 + i).write_volatile(0xFFFFFFFF);
            }
            
            gicc.add(0).write_volatile(0x1);
            gicc.add(1).write_volatile(0xF0);
        }
    }
    
    pub fn enable_interrupt(&self, irq: u32) {
        unsafe {
            let gicd = self.distributor_base as *mut u32;
            let reg = 0x100 + (irq / 32) * 4;
            let bit = irq % 32;
            gicd.add(reg as usize).write_volatile(1 << bit);
        }
    }
    
    pub fn disable_interrupt(&self, irq: u32) {
        unsafe {
            let gicd = self.distributor_base as *mut u32;
            let reg = 0x180 + (irq / 32) * 4;
            let bit = irq % 32;
            gicd.add(reg as usize).write_volatile(1 << bit);
        }
    }
    
    pub fn set_priority(&self, irq: u32, priority: u8) {
        unsafe {
            let gicd = self.distributor_base as *mut u32;
            let reg = 0x400 + (irq / 4) * 4;
            let shift = (irq % 4) * 8;
            let mut value = gicd.add(reg as usize).read_volatile();
            value &= !(0xFF << shift);
            value |= (priority as u32) << shift;
            gicd.add(reg as usize).write_volatile(value);
        }
    }
    
    pub fn set_target(&self, irq: u32, cpu_mask: u8) {
        unsafe {
            let gicd = self.distributor_base as *mut u32;
            let reg = 0x800 + (irq / 4) * 4;
            let shift = (irq % 4) * 8;
            let mut value = gicd.add(reg as usize).read_volatile();
            value &= !(0xFF << shift);
            value |= (cpu_mask as u32) << shift;
            gicd.add(reg as usize).write_volatile(value);
        }
    }
    
    pub fn acknowledge(&self) -> u32 {
        unsafe {
            let gicc = self.cpu_interface_base as *mut u32;
            gicc.add(3).read_volatile() & 0x3FF
        }
    }
    
    pub fn complete(&self, irq: u32) {
        unsafe {
            let gicc = self.cpu_interface_base as *mut u32;
            gicc.add(3).write_volatile(irq);
        }
    }
    
    pub fn get_running_priority(&self) -> u32 {
        unsafe {
            let gicc = self.cpu_interface_base as *mut u32;
            gicc.add(4).read_volatile() & 0xFF
        }
    }
}

static GIC: Mutex<Option<GicV2>> = Mutex::new(None);

pub fn init() {
    let mut gic = GIC.lock();
    *gic = Some(GicV2::new(GICD_BASE, GICC_BASE));
    gic.as_ref().unwrap().init();
    
    info!("GICv2 driver initialized");
}

pub fn enable_interrupt(irq: u32) {
    let gic = GIC.lock();
    if let Some(ref g) = *gic {
        g.enable_interrupt(irq);
    }
}

pub fn disable_interrupt(irq: u32) {
    let gic = GIC.lock();
    if let Some(ref g) = *gic {
        g.disable_interrupt(irq);
    }
}

pub fn set_priority(irq: u32, priority: u8) {
    let gic = GIC.lock();
    if let Some(ref g) = *gic {
        g.set_priority(irq, priority);
    }
}

pub fn set_target(irq: u32, cpu_mask: u8) {
    let gic = GIC.lock();
    if let Some(ref g) = *gic {
        g.set_target(irq, cpu_mask);
    }
}

pub fn acknowledge() -> u32 {
    let gic = GIC.lock();
    if let Some(ref g) = *gic {
        g.acknowledge()
    } else {
        0x3FF
    }
}

pub fn complete(irq: u32) {
    let gic = GIC.lock();
    if let Some(ref g) = *gic {
        g.complete(irq);
    }
}

pub fn get_running_priority() -> u32 {
    let gic = GIC.lock();
    if let Some(ref g) = *gic {
        g.get_running_priority()
    } else {
        0xFF
    }
}