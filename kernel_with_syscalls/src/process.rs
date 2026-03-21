use core::sync::atomic::{AtomicU64, Ordering};
use core::arch::asm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Ready,
    Running,
    Blocked,
    Terminated,
}

#[derive(Debug, Clone, Copy)]
pub struct ProcessId(u64);

impl ProcessId {
    pub fn new(id: u64) -> Self {
        ProcessId(id)
    }
    
    pub fn value(&self) -> u64 {
        self.0
    }
}

#[repr(C, align(16))]
#[derive(Debug)]
pub struct ProcessContext {
    pub x19: u64,
    pub x20: u64,
    pub x21: u64,
    pub x22: u64,
    pub x23: u64,
    pub x24: u64,
    pub x25: u64,
    pub x26: u64,
    pub x27: u64,
    pub x28: u64,
    pub fp: u64,
    pub lr: u64,
    pub sp: u64,
    pub pc: u64,
    pub pstate: u64,
}

impl ProcessContext {
    pub fn new() -> Self {
        ProcessContext {
            x19: 0,
            x20: 0,
            x21: 0,
            x22: 0,
            x23: 0,
            x24: 0,
            x25: 0,
            x26: 0,
            x27: 0,
            x28: 0,
            fp: 0,
            lr: 0,
            sp: 0,
            pc: 0,
            pstate: 0,
        }
    }
    
    pub fn set_entry_point(&mut self, entry: u64, stack_top: u64) {
        self.pc = entry;
        self.sp = stack_top;
        self.lr = 0; // Return address - will cause exception if process returns
        self.pstate = 0x3c5; // EL0t, DAIF masked
    }
}

pub struct ProcessControlBlock {
    pub pid: ProcessId,
    pub state: ProcessState,
    pub context: ProcessContext,
    pub priority: u8,
    pub stack_base: u64,
    pub stack_size: usize,
}

impl ProcessControlBlock {
    pub fn new(pid: ProcessId, entry_point: u64, stack_base: u64, stack_size: usize) -> Self {
        let mut context = ProcessContext::new();
        context.set_entry_point(entry_point, stack_base + stack_size as u64);
        
        ProcessControlBlock {
            pid,
            state: ProcessState::Ready,
            context,
            priority: 1,
            stack_base,
            stack_size,
        }
    }
}

static NEXT_PID: AtomicU64 = AtomicU64::new(1);

pub fn allocate_pid() -> ProcessId {
    ProcessId::new(NEXT_PID.fetch_add(1, Ordering::Relaxed))
}

pub unsafe fn save_context(context: *mut ProcessContext) {
    asm!(
        "stp x19, x20, [{0}, #0]",
        "stp x21, x22, [{0}, #16]",
        "stp x23, x24, [{0}, #32]",
        "stp x25, x26, [{0}, #48]",
        "stp x27, x28, [{0}, #64]",
        "stp x29, x30, [{0}, #80]",
        "mov x1, sp",
        "str x1, [{0}, #96]",
        "str x30, [{0}, #104]",
        "mrs x1, nzcv",
        "mrs x2, daif",
        "orr x1, x1, x2, lsl #28",
        "str x1, [{0}, #112]",
        in(reg) context,
        options(nostack, preserves_flags)
    );
}

pub unsafe fn restore_context(context: *const ProcessContext) -> ! {
    asm!(
        "ldp x19, x20, [{0}, #0]",
        "ldp x21, x22, [{0}, #16]",
        "ldp x23, x24, [{0}, #32]",
        "ldp x25, x26, [{0}, #48]",
        "ldp x27, x28, [{0}, #64]",
        "ldp x29, x30, [{0}, #80]",
        "ldr x1, [{0}, #96]",
        "mov sp, x1",
        "ldr x1, [{0}, #104]",
        "ldr x2, [{0}, #112]",
        "msr nzcv, x2",
        "and x3, x2, #0xF0000000",
        "lsr x3, x3, #28",
        "msr daif, x3",
        "br x1",
        in(reg) context,
        options(noreturn)
    );
}

pub unsafe fn switch_to_user(entry: u64, stack_top: u64) -> ! {
    asm!(
        "mov x2, #0x3c5",
        "msr spsr_el1, x2",
        "msr elr_el1, x0",
        "mov sp, x1",
        "eret",
        in("x0") entry,
        in("x1") stack_top,
        options(noreturn)
    );
}