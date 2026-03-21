use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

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

/// x86_64 Process Context (replaces AArch64 ProcessContext)
#[repr(C, align(16))]
#[derive(Debug)]
pub struct ProcessContext {
    // Callee-saved registers
    pub rbx: u64,
    pub rbp: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,

    // Stack pointer
    pub rsp: u64,

    // Instruction pointer
    pub rip: u64,

    // Flags register
    pub rflags: u64,

    // Segment registers (simplified)
    pub cs: u64,
    pub ss: u64,
}

impl ProcessContext {
    pub fn new() -> Self {
        ProcessContext {
            rbx: 0,
            rbp: 0,
            r12: 0,
            r13: 0,
            r14: 0,
            r15: 0,
            rsp: 0,
            rip: 0,
            rflags: 0x202, // Interrupts enabled, reserved bit 1 set
            cs: 0x8,       // Kernel code segment
            ss: 0x10,      // Kernel data segment
        }
    }

    pub fn set_entry_point(&mut self, entry: u64, stack_top: u64) {
        self.rip = entry;
        self.rsp = stack_top;
        self.rflags = 0x202; // Interrupts enabled
        self.cs = 0x8; // Kernel code segment
        self.ss = 0x10; // Kernel data segment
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

/// Save x86_64 context (replaces AArch64 save_context)
pub unsafe fn save_context(context: *mut ProcessContext) {
    // TODO: Fix x86_64 assembly syntax for cross-compilation
    // core::arch::asm!(
    //     "mov [{0}], rbx",
    //     "mov [{0} + 8], rbp",
    //     "mov [{0} + 16], r12",
    //     "mov [{0} + 24], r13",
    //     "mov [{0} + 32], r14",
    //     "mov [{0} + 40], r15",
    //     "mov [{0} + 48], rsp",
    //     "lea rax, [rip]",
    //     "mov [{0} + 56], rax",
    //     "pushfq",
    //     "pop qword ptr [{0} + 64]",
    //     in(reg) context,
    //     options(nostack, preserves_flags)
    // );
}

/// Restore x86_64 context (replaces AArch64 restore_context)
pub unsafe fn restore_context(context: *const ProcessContext) -> ! {
    // TODO: Fix x86_64 assembly syntax for cross-compilation
    // core::arch::asm!(
    //     "mov rbx, [{0}]",
    //     "mov rbp, [{0} + 8]",
    //     "mov r12, [{0} + 16]",
    //     "mov r13, [{0} + 24]",
    //     "mov r14, [{0} + 32]",
    //     "mov r15, [{0} + 40]",
    //     "mov rsp, [{0} + 48]",
    //     "mov rax, [{0} + 64]",
    //     "push rax",
    //     "popfq",
    //     "mov rax, [{0} + 56]",
    //     "jmp rax",
    //     in(reg) context,
    //     options(noreturn)
    // );
    loop {
        core::hint::spin_loop();
    }
}

/// Switch to user mode (simplified - for x86_64)
pub unsafe fn switch_to_user(entry: u64, stack_top: u64) -> ! {
    // In x86_64, we would set up segment registers for user mode
    // and use iretq to switch to user mode
    // For now, just jump to entry point in kernel mode
    // TODO: Fix x86_64 assembly syntax for cross-compilation
    // core::arch::asm!(
    //     "mov rsp, {1}",
    //     "jmp {0}",
    //     in(reg) entry,
    //     in(reg) stack_top,
    //     options(noreturn)
    // );
    loop {
        core::hint::spin_loop();
    }
}
