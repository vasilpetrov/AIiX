#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context {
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

impl Context {
    pub const fn new() -> Self {
        Self {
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
    
    pub fn set_entry_point(&mut self, entry: u64, stack: u64) {
        self.pc = entry;
        self.sp = stack;
        self.pstate = 0x3c5;
    }
}

#[no_mangle]
pub extern "C" fn context_switch(old_context: *mut Context, new_context: *const Context) {
    unsafe {
        core::arch::asm!(
            "stp x19, x20, [x0, #0]",
            "stp x21, x22, [x0, #16]",
            "stp x23, x24, [x0, #32]",
            "stp x25, x26, [x0, #48]",
            "stp x27, x28, [x0, #64]",
            "stp x29, x30, [x0, #80]",
            "str x30, [x0, #96]",
            "mov x2, sp",
            "str x2, [x0, #104]",
            "adr x2, 1f",
            "str x2, [x0, #112]",
            "mrs x2, nzcv",
            "str x2, [x0, #120]",
            
            "ldp x19, x20, [x1, #0]",
            "ldp x21, x22, [x1, #16]",
            "ldp x23, x24, [x1, #32]",
            "ldp x25, x26, [x1, #48]",
            "ldp x27, x28, [x1, #64]",
            "ldp x29, x30, [x1, #80]",
            "ldr x2, [x1, #104]",
            "mov sp, x2",
            "ldr x2, [x1, #112]",
            "br x2",
            "ldr x2, [x1, #120]",
            "msr nzcv, x2",
            "1:",
            in("x0") old_context,
            in("x1") new_context,
            clobber_abi("C"),
        );
    }
}