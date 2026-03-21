use cortex_a::registers::*;
use tock_registers::interfaces::{Readable, Writeable};
use core::arch::global_asm;

global_asm!(
    ".section .text",
    ".global exception_vectors",
    "exception_vectors:",
    "    b sync_exception_current_el_sp0",
    "    .align 7",
    "    b irq_exception_current_el_sp0",
    "    .align 7",
    "    b fiq_exception_current_el_sp0",
    "    .align 7",
    "    b serror_exception_current_el_sp0",
    "    .align 7",
    "    b sync_exception_current_el_spx",
    "    .align 7",
    "    b irq_exception_current_el_spx",
    "    .align 7",
    "    b fiq_exception_current_el_spx",
    "    .align 7",
    "    b serror_exception_current_el_spx",
    "    .align 7",
    "    b sync_exception_lower_el_aarch64",
    "    .align 7",
    "    b irq_exception_lower_el_aarch64",
    "    .align 7",
    "    b fiq_exception_lower_el_aarch64",
    "    .align 7",
    "    b serror_exception_lower_el_aarch64",
    "    .align 7",
    "    b sync_exception_lower_el_aarch32",
    "    .align 7",
    "    b irq_exception_lower_el_aarch32",
    "    .align 7",
    "    b fiq_exception_lower_el_aarch32",
    "    .align 7",
    "    b serror_exception_lower_el_aarch32",
);

pub fn init() {
    unsafe {
        VBAR_EL1.set(exception_vectors as u64);
        
        info!("Exception vectors initialized at 0x{:x}", exception_vectors as u64);
    }
}

extern "C" {
    fn exception_vectors();
    fn irq_handler();
}

#[no_mangle]
pub extern "C" fn sync_exception_current_el_spx() -> ! {
    error!("Synchronous exception at EL1 using SPx");
    loop {}
}

#[no_mangle]
pub extern "C" fn irq_exception_current_el_spx() {
    unsafe {
        core::arch::asm!("bl {}", sym irq_handler);
    }
}

#[no_mangle]
pub extern "C" fn fiq_exception_current_el_spx() -> ! {
    error!("FIQ exception at EL1 using SPx");
    loop {}
}

#[no_mangle]
pub extern "C" fn serror_exception_current_el_spx() -> ! {
    error!("SError exception at EL1 using SPx");
    loop {}
}

use crate::syscall;

#[no_mangle]
pub extern "C" fn sync_exception_lower_el_aarch64() {
    let mut esr: u64;
    let mut far: u64;
    let mut elr: u64;
    let mut spsr: u64;
    let mut x0: u64;
    let mut x1: u64;
    let mut x2: u64;
    let mut x3: u64;
    let mut x4: u64;
    let mut x5: u64;
    let mut x8: u64;
    
    unsafe {
        core::arch::asm!(
            "mrs {esr}, esr_el1",
            "mrs {far}, far_el1",
            "mrs {elr}, elr_el1",
            "mrs {spsr}, spsr_el1",
            "mov {x0}, x0",
            "mov {x1}, x1",
            "mov {x2}, x2",
            "mov {x3}, x3",
            "mov {x4}, x4",
            "mov {x5}, x5",
            "mov {x8}, x8",
            esr = out(reg) esr,
            far = out(reg) far,
            elr = out(reg) elr,
            spsr = out(reg) spsr,
            x0 = out(reg) x0,
            x1 = out(reg) x1,
            x2 = out(reg) x2,
            x3 = out(reg) x3,
            x4 = out(reg) x4,
            x5 = out(reg) x5,
            x8 = out(reg) x8,
        );
    }
    
    let ec = (esr >> 26) & 0x3F;
    
    if ec == 0x15 || ec == 0x16 {
        let syscall_number = x8 as usize;
        let args = [x0 as usize, x1 as usize, x2 as usize, x3 as usize, x4 as usize, x5 as usize];
        
        let mut context = syscall::SyscallContext::new(syscall_number, &args);
        context.pid = 0;
        
        syscall::handle_syscall(&mut context);
        
        let result = context.result as u64;
        
        unsafe {
            core::arch::asm!(
                "mov x0, {result}",
                "eret",
                result = in(reg) result,
            );
        }
    } else {
        error!("Synchronous exception from lower EL (AArch64): EC=0x{:x}, ESR=0x{:x}, FAR=0x{:x}", ec, esr, far);
        loop {}
    }
}

#[no_mangle]
pub extern "C" fn irq_exception_lower_el_aarch64() -> ! {
    error!("IRQ exception from lower EL (AArch64)");
    loop {}
}

#[no_mangle]
pub extern "C" fn fiq_exception_lower_el_aarch64() -> ! {
    error!("FIQ exception from lower EL (AArch64)");
    loop {}
}

#[no_mangle]
pub extern "C" fn serror_exception_lower_el_aarch64() -> ! {
    error!("SError exception from lower EL (AArch64)");
    loop {}
}

#[no_mangle]
pub extern "C" fn sync_exception_lower_el_aarch32() -> ! {
    error!("Synchronous exception from lower EL (AArch32)");
    loop {}
}

#[no_mangle]
pub extern "C" fn irq_exception_lower_el_aarch32() -> ! {
    error!("IRQ exception from lower EL (AArch32)");
    loop {}
}

#[no_mangle]
pub extern "C" fn fiq_exception_lower_el_aarch32() -> ! {
    error!("FIQ exception from lower EL (AArch32)");
    loop {}
}

#[no_mangle]
pub extern "C" fn serror_exception_lower_el_aarch32() -> ! {
    error!("SError exception from lower EL (AArch32)");
    loop {}
}

#[no_mangle]
pub extern "C" fn sync_exception_current_el_sp0() {
    error!("Synchronous exception at EL1 using SP0");
    loop {}
}

#[no_mangle]
pub extern "C" fn irq_exception_current_el_sp0() {
    error!("IRQ exception at EL1 using SP0");
    loop {}
}

#[no_mangle]
pub extern "C" fn fiq_exception_current_el_sp0() {
    error!("FIQ exception at EL1 using SP0");
    loop {}
}

#[no_mangle]
pub extern "C" fn serror_exception_current_el_sp0() {
    error!("SError exception at EL1 using SP0");
    loop {}
}