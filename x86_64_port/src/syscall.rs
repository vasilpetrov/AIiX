use crate::arch::vga;
use crate::ipc::IPC;
use crate::scheduler::SCHEDULER;
use alloc::format;
use alloc::string::ToString;
use alloc::vec;

#[repr(u64)]
#[derive(Debug, Clone, Copy)]
pub enum SyscallNumber {
    Write = 0,
    Exit = 1,
    Fork = 2,
    GetPid = 3,
    Yield = 4,
    IpcSend = 5,
    IpcReceive = 6,
    IpcCreateQueue = 7,
    IpcDestroyQueue = 8,
}

/// x86_64 Syscall Registers (replaces AArch64 x0-x6)
/// In x86_64 Linux syscall convention:
/// rax = syscall number / return value
/// rdi = arg1, rsi = arg2, rdx = arg3, r10 = arg4, r8 = arg5, r9 = arg6
pub struct SyscallRegisters {
    pub rax: u64, // syscall number / return value
    pub rdi: u64, // arg1
    pub rsi: u64, // arg2
    pub rdx: u64, // arg3
    pub r10: u64, // arg4
    pub r8: u64,  // arg5
    pub r9: u64,  // arg6
}

impl SyscallRegisters {
    pub fn new() -> Self {
        SyscallRegisters {
            rax: 0,
            rdi: 0,
            rsi: 0,
            rdx: 0,
            r10: 0,
            r8: 0,
            r9: 0,
        }
    }

    /// Convert from x86_64 context (simplified)
    pub fn from_context(context: &[u64; 16]) -> Self {
        SyscallRegisters {
            rax: context[0],
            rdi: context[1],
            rsi: context[2],
            rdx: context[3],
            r10: context[4],
            r8: context[5],
            r9: context[6],
        }
    }

    /// Convert to x86_64 context (simplified)
    pub fn to_context(&self, context: &mut [u64; 16]) {
        context[0] = self.rax;
        context[1] = self.rdi;
        context[2] = self.rsi;
        context[3] = self.rdx;
        context[4] = self.r10;
        context[5] = self.r8;
        context[6] = self.r9;
    }
}

/// Handle a syscall (x86_64 version)
pub fn handle_syscall(regs: &mut SyscallRegisters) {
    match regs.rax {
        0 => sys_write(regs),             // write
        1 => sys_exit(regs),              // exit
        2 => sys_fork(regs),              // fork
        3 => sys_getpid(regs),            // getpid
        4 => sys_yield(regs),             // yield
        5 => sys_ipc_send(regs),          // ipc_send
        6 => sys_ipc_receive(regs),       // ipc_receive
        7 => sys_ipc_create_queue(regs),  // ipc_create_queue
        8 => sys_ipc_destroy_queue(regs), // ipc_destroy_queue
        _ => {
            // Unknown syscall
            regs.rax = !0; // Return -1 for unknown syscall
            vga::print("Unknown syscall: ");
            vga::println(&regs.rax.to_string());
        }
    }
}

/// Write syscall (uses VGA instead of UART)
fn sys_write(regs: &mut SyscallRegisters) {
    let fd = regs.rdi;
    let buf_ptr = regs.rsi as *const u8;
    let count = regs.rdx as usize;

    vga::print("[write: fd=");
    vga::print(&fd.to_string());
    vga::print(", size=");
    vga::print(&count.to_string());
    vga::print(", ptr=");
    vga::print(&format!("{:#x}", buf_ptr as u64));
    vga::println("]");

    // For now, just acknowledge the write
    // In real implementation, we would write to VGA or serial
    regs.rax = count as u64; // Return number of bytes written
}

/// Exit syscall
fn sys_exit(regs: &mut SyscallRegisters) {
    let status = regs.rdi;
    let current_pid = SCHEDULER.get_current_pid();

    vga::print("[exit: status=");
    vga::print(&status.to_string());
    vga::println("]");

    if let Some(pid) = current_pid {
        SCHEDULER.exit_process(pid, status);
    }

    // Syscall doesn't return
    regs.rax = 0;
}

/// Fork syscall (simplified)
fn sys_fork(regs: &mut SyscallRegisters) {
    vga::println("[fork]");

    // For now, return -1 (not implemented)
    regs.rax = !0;
}

/// Getpid syscall
fn sys_getpid(regs: &mut SyscallRegisters) {
    let pid = SCHEDULER.get_current_pid().unwrap_or(0);
    vga::print("[getpid: returning ");
    vga::print(&pid.to_string());
    vga::println("]");
    regs.rax = pid;
}

/// Yield syscall
fn sys_yield(regs: &mut SyscallRegisters) {
    vga::println("[yield]");

    // Get current PCB (simplified)
    let current_pid = SCHEDULER.get_current_pid();

    if let Some(_pid) = current_pid {
        // In real implementation, we would yield to scheduler
        // For now, just acknowledge
        regs.rax = 0;
    } else {
        regs.rax = !0; // No current process
    }
}

/// IPC Send syscall
fn sys_ipc_send(regs: &mut SyscallRegisters) {
    let receiver = regs.rdi;
    let msg_ptr = regs.rsi as *const u8;
    let size = regs.rdx as usize;
    let msg_type = regs.r10;

    vga::print("[ipc_send: to=");
    vga::print(&receiver.to_string());
    vga::print(", size=");
    vga::print(&size.to_string());
    vga::print(", type=");
    vga::print(&msg_type.to_string());
    vga::println("]");

    // Create a dummy message
    let mut message_data = vec![0u8; size];
    unsafe {
        core::ptr::copy_nonoverlapping(msg_ptr, message_data.as_mut_ptr(), size);
    }

    // Send message via IPC
    match IPC.send_message(receiver, &message_data, msg_type as u32) {
        Ok(_) => regs.rax = 0,   // Success
        Err(_) => regs.rax = !0, // Error
    }
}

/// IPC Receive syscall
fn sys_ipc_receive(regs: &mut SyscallRegisters) {
    let buf_ptr = regs.rdi as *mut u8;
    let buf_size = regs.rsi as usize;
    let msg_type = regs.rdx;

    vga::print("[ipc_receive: buf=");
    vga::print(&format!("{:#x}", buf_ptr as u64));
    vga::print(", size=");
    vga::print(&buf_size.to_string());
    vga::print(", type=");
    vga::print(&msg_type.to_string());
    vga::println("]");

    let current_pid = SCHEDULER.get_current_pid().unwrap_or(0);

    // Receive message via IPC
    match IPC.receive_message(current_pid, buf_ptr, buf_size, msg_type as u32) {
        Ok(size) => regs.rax = size as u64, // Return message size
        Err(_) => regs.rax = !0,            // Error or no message
    }
}

/// IPC Create Queue syscall
fn sys_ipc_create_queue(regs: &mut SyscallRegisters) {
    vga::println("[ipc_create_queue]");

    let current_pid = SCHEDULER.get_current_pid().unwrap_or(0);

    match IPC.create_queue(current_pid) {
        Ok(_) => regs.rax = 0,   // Success
        Err(_) => regs.rax = !0, // Error
    }
}

/// IPC Destroy Queue syscall
fn sys_ipc_destroy_queue(regs: &mut SyscallRegisters) {
    vga::println("[ipc_destroy_queue]");

    let current_pid = SCHEDULER.get_current_pid().unwrap_or(0);

    match IPC.remove_queue(current_pid) {
        Ok(_) => regs.rax = 0,   // Success
        Err(_) => regs.rax = !0, // Error
    }
}

/// x86_64 syscall entry (replaces AArch64 syscall_entry)
pub unsafe fn syscall_entry() -> ! {
    // In x86_64, syscall enters via syscall instruction
    // This would save registers and call handle_syscall
    // For now, just hang
    loop {}
}
