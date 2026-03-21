use core::arch::asm;
use alloc::vec;
use alloc::format;
use crate::scheduler::SCHEDULER;
use crate::ipc::IPC;
use crate::uart;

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
        0 => syscall_write(regs),          // write
        1 => syscall_exit(regs),           // exit
        2 => syscall_fork(regs),           // fork
        3 => syscall_getpid(regs),         // getpid
        4 => syscall_yield(regs),          // yield
        5 => syscall_ipc_send(regs),       // ipc_send
        6 => syscall_ipc_receive(regs),    // ipc_receive
        7 => syscall_ipc_create_queue(regs), // ipc_create_queue
        8 => syscall_ipc_destroy_queue(regs), // ipc_destroy_queue
        _ => {
            // Unknown syscall
            regs.x0 = !0;  // Return -1 (error)
        }
    }
}

fn syscall_write(regs: &mut SyscallRegisters) {
    // x1: file descriptor (1 = stdout, 2 = stderr)
    // x2: buffer pointer (simulated as character code in this simplified version)
    // x3: buffer size
    
    let fd = regs.x1;
    let buffer_ptr = regs.x2;
    let buffer_size = regs.x3 as usize;
    
    // Only handle stdout and stderr
    if fd != 1 && fd != 2 {
        regs.x0 = !0;  // Error: invalid file descriptor
        return;
    }
    
    // In a real implementation, we would:
    // 1. Validate the buffer pointer
    // 2. Copy data from user space
    // 3. Write to UART
    
    // For this simplified version, we'll just print a message
    // indicating what would be written
    let message = format!("[write: fd={}, size={}, ptr=0x{:x}]\r\n", 
                         fd, buffer_size, buffer_ptr);
    uart::puts(&message);
    
    // Return number of bytes "written"
    regs.x0 = buffer_size as u64;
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

fn syscall_ipc_send(regs: &mut SyscallRegisters) {
    // x1: receiver PID
    // x2: message data pointer (ignored in this simplified version)
    // x3: message size
    // x4: message type
    
    let receiver = regs.x1;
    let msg_size = regs.x3 as usize;
    let msg_type = regs.x4 as u32;
    
    // Get current PID
    let sender = SCHEDULER.get_current_pid().unwrap_or(0);
    
    if sender == 0 {
        regs.x0 = !0;  // Error: no current process
        return;
    }
    
    // Create dummy message data
    let dummy_data = vec![0u8; msg_size.min(256)];
    
    // Send message
    match IPC.send_message(sender, receiver, &dummy_data, msg_type) {
        Ok(()) => regs.x0 = msg_size as u64,  // Success: return bytes sent
        Err(_) => regs.x0 = !0,               // Error: return -1
    }
}

fn syscall_ipc_receive(regs: &mut SyscallRegisters) {
    // x1: buffer pointer (ignored in this simplified version)
    // x2: buffer size
    // x3: message type filter (0 = any type)
    
    let buffer_size = regs.x2 as usize;
    let msg_type_filter = regs.x3 as u32;
    
    // Get current PID
    let receiver = SCHEDULER.get_current_pid().unwrap_or(0);
    
    if receiver == 0 {
        regs.x0 = !0;  // Error: no current process
        return;
    }
    
    // Check for messages
    if let Some(message) = IPC.receive_message(receiver) {
        // Check type filter
        if msg_type_filter == 0 || message.msg_type == msg_type_filter {
            // Return message size (capped to buffer size)
            let return_size = message.size().min(buffer_size);
            regs.x0 = return_size as u64;  // Success: return bytes received
            regs.x1 = message.sender;      // Return sender PID in x1
            regs.x2 = message.msg_type as u64;  // Return message type in x2
        } else {
            // Wrong message type, put it back (simplified - in reality would need to re-queue)
            regs.x0 = 0;  // No message received
        }
    } else {
        regs.x0 = 0;  // No message available
    }
}

fn syscall_ipc_create_queue(regs: &mut SyscallRegisters) {
    // Get current PID
    let pid = SCHEDULER.get_current_pid().unwrap_or(0);
    
    if pid == 0 {
        regs.x0 = !0;  // Error: no current process
        return;
    }
    
    // Create message queue for this process
    match IPC.create_queue(pid) {
        Ok(()) => regs.x0 = 0,   // Success
        Err(_) => regs.x0 = !0,  // Error
    }
}

fn syscall_ipc_destroy_queue(regs: &mut SyscallRegisters) {
    // Get current PID
    let pid = SCHEDULER.get_current_pid().unwrap_or(0);
    
    if pid == 0 {
        regs.x0 = !0;  // Error: no current process
        return;
    }
    
    // Destroy message queue for this process
    match IPC.remove_queue(pid) {
        Ok(()) => regs.x0 = 0,   // Success
        Err(_) => regs.x0 = !0,  // Error
    }
}

pub unsafe fn syscall_entry() -> ! {
    asm!(
        "svc #0",
        options(noreturn)
    );
}