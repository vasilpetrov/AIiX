use core::arch::asm;
use crate::scheduler::SCHEDULER;

#[repr(u64)]
#[derive(Debug, Clone, Copy)]
pub enum SyscallNumber {
    Write = 0,
    Exit = 1,
    Fork = 2,
    GetPid = 3,
    Yield = 4,
}

pub struct SyscallRegisters {
    pub x0: u64,  // syscall number / return value
    pub x1: u64,  // arg1
    pub x2: u64,  // arg2
    pub x3: u64,  // arg3
    pub x4: u64,  // arg4
    pub x5: u64,  // arg5
    pub x6: u64,  // arg6
}

impl SyscallRegisters {
    pub fn new() -> Self {
        SyscallRegisters {
            x0: 0,
            x1: 0,
            x2: 0,
            x3: 0,
            x4: 0,
            x5: 0,
            x6: 0,
        }
    }
    
    pub fn from_context(context: &[u64; 31]) -> Self {
        SyscallRegisters {
            x0: context[0],
            x1: context[1],
            x2: context[2],
            x3: context[3],
            x4: context[4],
            x5: context[5],
            x6: context[6],
        }
    }
    
    pub fn to_context(&self, context: &mut [u64; 31]) {
        context[0] = self.x0;
        context[1] = self.x1;
        context[2] = self.x2;
        context[3] = self.x3;
        context[4] = self.x4;
        context[5] = self.x5;
        context[6] = self.x6;
    }
}

pub fn handle_syscall(regs: &mut SyscallRegisters) {
    let syscall_num = regs.x0;
    
    match syscall_num {
        0 => syscall_write(regs),      // write
        1 => syscall_exit(regs),       // exit
        2 => syscall_fork(regs),       // fork
        3 => syscall_getpid(regs),     // getpid
        4 => syscall_yield(regs),      // yield
        _ => {
            // Unknown syscall
            regs.x0 = !0;  // Return -1 (error)
        }
    }
}

fn syscall_write(regs: &mut SyscallRegisters) {
    // For now, just return success without actual output
    // In a real implementation, this would write to UART or other output
    regs.x0 = regs.x2;  // Return number of bytes "written"
}

fn syscall_exit(regs: &mut SyscallRegisters) {
    // Exit status is in x1
    let status = regs.x1;
    
    // Get current PID
    if let Some(current_pid) = SCHEDULER.get_current_pid() {
        // Terminate the process
        SCHEDULER.exit_process(current_pid, status);
    }
    
    regs.x0 = 0;  // Success
}

fn syscall_fork(regs: &mut SyscallRegisters) {
    // For now, return 0 (child PID) to simulate success
    // In a real implementation, this would create a new process
    regs.x0 = 0;  // Child PID (0 in child process)
}

fn syscall_getpid(regs: &mut SyscallRegisters) {
    // Return current PID if available, otherwise 0
    regs.x0 = SCHEDULER.get_current_pid().unwrap_or(0);
}

fn syscall_yield(regs: &mut SyscallRegisters) {
    // Yield CPU to another process
    // Note: This is a simplified version - in reality we'd need
    // to get the current PCB pointer and pass it to yield_cpu
    regs.x0 = 0;  // Success
}

pub unsafe fn syscall_entry() -> ! {
    asm!(
        "svc #0",
        options(noreturn)
    );
}