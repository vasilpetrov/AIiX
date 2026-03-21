use spin::Mutex;
use crate::mm::{PhysicalAddress, VirtualAddress};

pub mod scheduler;
pub mod context;
pub mod capability;

static PROCESS_TABLE: Mutex<ProcessTable> = Mutex::new(ProcessTable::new());

pub struct Process {
    pub pid: u64,
    pub state: ProcessState,
    pub context: context::Context,
    pub address_space: AddressSpace,
    pub capabilities: Capability,
}

pub enum ProcessState {
    Running,
    Ready,
    Blocked,
    Terminated,
}

pub struct AddressSpace {
    pub page_table_root: PhysicalAddress,
    pub stack_base: VirtualAddress,
    pub heap_base: VirtualAddress,
}

pub use capability::Capability;

impl Process {
    pub fn new(pid: u64, capabilities: Capability) -> Self {
        Self {
            pid,
            state: ProcessState::Ready,
            context: context::Context::new(),
            address_space: AddressSpace {
                page_table_root: PhysicalAddress::new(0),
                stack_base: VirtualAddress::new(0),
                heap_base: VirtualAddress::new(0),
            },
            capabilities,
        }
    }
}

struct ProcessTable {
    processes: [Option<Process>; 256],
    next_pid: u64,
}

impl ProcessTable {
    const fn new() -> Self {
        Self {
            processes: [const { None }; 256],
            next_pid: 1,
        }
    }
    
    fn allocate_pid(&mut self) -> Option<u64> {
        let pid = self.next_pid;
        self.next_pid += 1;
        
        if pid < 256 {
            Some(pid)
        } else {
            None
        }
    }
    
    fn create_process(&mut self, capabilities: Capability) -> Option<&mut Process> {
        let pid = self.allocate_pid()?;
        
        for slot in &mut self.processes {
            if slot.is_none() {
                *slot = Some(Process::new(pid, capabilities));
                return slot.as_mut();
            }
        }
        
        None
    }
    
    fn get_process(&mut self, pid: u64) -> Option<&mut Process> {
        self.processes.iter_mut()
            .find(|p| p.as_ref().map(|proc| proc.pid == pid).unwrap_or(false))
            .and_then(|p| p.as_mut())
    }
}

pub fn init() {
    info!("Process management initialized");
    
    capability::init();
    
    let mut table = PROCESS_TABLE.lock();
    
    if let Some(init_process) = table.create_process(Capability::full()) {
        capability::register_process(init_process.pid, init_process.capabilities.clone())
            .expect("Failed to register init process capabilities");
        
        info!("Created init process with PID {}", init_process.pid);
    }
}

pub fn create_process(capabilities: Capability) -> Option<u64> {
    let mut table = PROCESS_TABLE.lock();
    table.create_process(capabilities).map(|p| {
        capability::register_process(p.pid, p.capabilities.clone())
            .expect("Failed to register process capabilities");
        p.pid
    })
}

pub fn get_process(pid: u64) -> Option<&'static mut Process> {
    unsafe {
        let table = PROCESS_TABLE.lock();
        let ptr = table.get_process(pid)? as *mut Process;
        Some(&mut *ptr)
    }
}