use core::cell::UnsafeCell;
use alloc::vec::Vec;
use crate::process::{ProcessControlBlock, ProcessState, allocate_pid, save_context, restore_context};
use crate::ipc::IPC;

pub static SCHEDULER: Scheduler = Scheduler::new();

pub struct Scheduler {
    processes: UnsafeCell<Vec<ProcessControlBlock>>,
    current_pid: UnsafeCell<Option<u64>>,
}

unsafe impl Sync for Scheduler {}

impl Scheduler {
    pub const fn new() -> Self {
        Scheduler {
            processes: UnsafeCell::new(Vec::new()),
            current_pid: UnsafeCell::new(None),
        }
    }
    
    pub fn init(&self) {
        unsafe {
            *self.processes.get() = Vec::new();
            *self.current_pid.get() = None;
        }
    }
    
    pub fn create_process(&self, entry_point: u64, stack_base: u64, stack_size: usize) -> u64 {
        let pid = allocate_pid();
        let pcb = ProcessControlBlock::new(pid, entry_point, stack_base, stack_size);
        
        unsafe {
            (*self.processes.get()).push(pcb);
        }
        
        let pid_value = pid.value();
        
        // Create IPC queue for the new process
        let _ = IPC.create_queue(pid_value);
        
        pid_value
    }
    
    pub fn schedule(&self, current_context: Option<*mut ProcessControlBlock>) -> Option<&'static mut ProcessControlBlock> {
        unsafe {
            let processes = &mut *self.processes.get();
            
            if processes.is_empty() {
                return None;
            }
            
            // Save current context if provided
            if let Some(context) = current_context {
                save_context(&mut (*context).context);
            }
            
            // Simple round-robin scheduler
            let current = *self.current_pid.get();
            let next_index = match current {
                Some(pid) => {
                    processes.iter()
                        .position(|p| p.pid.value() == pid)
                        .map(|idx| (idx + 1) % processes.len())
                        .unwrap_or(0)
                }
                None => 0,
            };
            
            if next_index < processes.len() {
                let next_pid = processes[next_index].pid.value();
                *self.current_pid.get() = Some(next_pid);
                
                // Get a mutable reference to the PCB
                // This is safe because we have exclusive access to the scheduler
                let pcb_ptr = processes.as_mut_ptr().add(next_index);
                Some(&mut *pcb_ptr)
            } else {
                None
            }
        }
    }
    
    pub fn context_switch(&self, from: Option<*mut ProcessControlBlock>, to: *mut ProcessControlBlock) -> ! {
        unsafe {
            // Save current context if provided
            if let Some(context) = from {
                save_context(&mut (*context).context);
            }
            
            // Restore the new context
            restore_context(&(*to).context);
        }
    }
    
    pub fn get_process_count(&self) -> usize {
        unsafe {
            (*self.processes.get()).len()
        }
    }
    
    pub fn get_current_pid(&self) -> Option<u64> {
        unsafe {
            *self.current_pid.get()
        }
    }
    
    pub fn yield_cpu(&self, current_pcb: *mut ProcessControlBlock) -> Option<&'static mut ProcessControlBlock> {
        unsafe {
            // Mark current process as ready
            (*current_pcb).state = ProcessState::Ready;
            
            // Schedule next process
            self.schedule(Some(current_pcb))
        }
    }
    
    pub fn exit_process(&self, pid: u64, _status: u64) {
        unsafe {
            let processes = &mut *self.processes.get();
            
            // Find and remove the process
            if let Some(index) = processes.iter().position(|p| p.pid.value() == pid) {
                processes.remove(index);
            }
            
            // If current process exited, clear current PID
            if *self.current_pid.get() == Some(pid) {
                *self.current_pid.get() = None;
            }
        }
        
        // Clean up IPC queue for the terminated process
        let _ = IPC.remove_queue(pid);
    }
}