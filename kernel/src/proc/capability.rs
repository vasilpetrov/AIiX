use spin::Mutex;
use crate::proc::Process;

#[derive(Clone)]
pub struct Capability {
    pub can_allocate_memory: bool,
    pub can_create_processes: bool,
    pub can_access_io: bool,
    pub can_access_network: bool,
    pub can_access_filesystem: bool,
    pub can_access_graphics: bool,
    pub can_access_storage: bool,
    pub can_modify_kernel: bool,
}

impl Capability {
    pub const fn new() -> Self {
        Self {
            can_allocate_memory: false,
            can_create_processes: false,
            can_access_io: false,
            can_access_network: false,
            can_access_filesystem: false,
            can_access_graphics: false,
            can_access_storage: false,
            can_modify_kernel: false,
        }
    }
    
    pub const fn full() -> Self {
        Self {
            can_allocate_memory: true,
            can_create_processes: true,
            can_access_io: true,
            can_access_network: true,
            can_access_filesystem: true,
            can_access_graphics: true,
            can_access_storage: true,
            can_modify_kernel: true,
        }
    }
    
    pub const fn minimal() -> Self {
        Self::new()
    }
    
    pub fn check_memory_allocation(&self) -> Result<(), CapabilityError> {
        if self.can_allocate_memory {
            Ok(())
        } else {
            Err(CapabilityError::MemoryAllocationDenied)
        }
    }
    
    pub fn check_process_creation(&self) -> Result<(), CapabilityError> {
        if self.can_create_processes {
            Ok(())
        } else {
            Err(CapabilityError::ProcessCreationDenied)
        }
    }
    
    pub fn check_io_access(&self) -> Result<(), CapabilityError> {
        if self.can_access_io {
            Ok(())
        } else {
            Err(CapabilityError::IoAccessDenied)
        }
    }
    
    pub fn check_network_access(&self) -> Result<(), CapabilityError> {
        if self.can_access_network {
            Ok(())
        } else {
            Err(CapabilityError::NetworkAccessDenied)
        }
    }
    
    pub fn check_filesystem_access(&self) -> Result<(), CapabilityError> {
        if self.can_access_filesystem {
            Ok(())
        } else {
            Err(CapabilityError::FilesystemAccessDenied)
        }
    }
    
    pub fn check_graphics_access(&self) -> Result<(), CapabilityError> {
        if self.can_access_graphics {
            Ok(())
        } else {
            Err(CapabilityError::GraphicsAccessDenied)
        }
    }
    
    pub fn check_storage_access(&self) -> Result<(), CapabilityError> {
        if self.can_access_storage {
            Ok(())
        } else {
            Err(CapabilityError::StorageAccessDenied)
        }
    }
    
    pub fn check_kernel_modification(&self) -> Result<(), CapabilityError> {
        if self.can_modify_kernel {
            Ok(())
        } else {
            Err(CapabilityError::KernelModificationDenied)
        }
    }
}

#[derive(Debug)]
pub enum CapabilityError {
    MemoryAllocationDenied,
    ProcessCreationDenied,
    IoAccessDenied,
    NetworkAccessDenied,
    FilesystemAccessDenied,
    GraphicsAccessDenied,
    StorageAccessDenied,
    KernelModificationDenied,
    InvalidCapability,
}

pub struct CapabilityManager {
    process_capabilities: Vec<(u64, Capability)>,
}

impl CapabilityManager {
    pub fn new() -> Self {
        Self {
            process_capabilities: Vec::new(),
        }
    }
    
    pub fn register_process(&mut self, pid: u64, capabilities: Capability) -> Result<(), CapabilityError> {
        if self.process_capabilities.iter().any(|(p, _)| *p == pid) {
            return Err(CapabilityError::InvalidCapability);
        }
        
        self.process_capabilities.push((pid, capabilities));
        Ok(())
    }
    
    pub fn get_capabilities(&self, pid: u64) -> Option<&Capability> {
        self.process_capabilities.iter()
            .find(|(p, _)| *p == pid)
            .map(|(_, c)| c)
    }
    
    pub fn update_capabilities(&mut self, pid: u64, capabilities: Capability) -> Result<(), CapabilityError> {
        for (p, c) in &mut self.process_capabilities {
            if *p == pid {
                *c = capabilities;
                return Ok(());
            }
        }
        
        Err(CapabilityError::InvalidCapability)
    }
    
    pub fn drop_capabilities(&mut self, pid: u64, capability_mask: u32) -> Result<(), CapabilityError> {
        for (p, c) in &mut self.process_capabilities {
            if *p == pid {
                if capability_mask & 0x01 != 0 {
                    c.can_allocate_memory = false;
                }
                if capability_mask & 0x02 != 0 {
                    c.can_create_processes = false;
                }
                if capability_mask & 0x04 != 0 {
                    c.can_access_io = false;
                }
                if capability_mask & 0x08 != 0 {
                    c.can_access_network = false;
                }
                if capability_mask & 0x10 != 0 {
                    c.can_access_filesystem = false;
                }
                if capability_mask & 0x20 != 0 {
                    c.can_access_graphics = false;
                }
                if capability_mask & 0x40 != 0 {
                    c.can_access_storage = false;
                }
                if capability_mask & 0x80 != 0 {
                    c.can_modify_kernel = false;
                }
                return Ok(());
            }
        }
        
        Err(CapabilityError::InvalidCapability)
    }
    
    pub fn check_process_capability(&self, pid: u64, check: fn(&Capability) -> Result<(), CapabilityError>) -> Result<(), CapabilityError> {
        if let Some(capabilities) = self.get_capabilities(pid) {
            check(capabilities)
        } else {
            Err(CapabilityError::InvalidCapability)
        }
    }
}

static CAPABILITY_MANAGER: Mutex<CapabilityManager> = Mutex::new(CapabilityManager::new());

pub fn init() {
    info!("Capability system initialized");
}

pub fn register_process(pid: u64, capabilities: Capability) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().register_process(pid, capabilities)
}

pub fn get_capabilities(pid: u64) -> Option<Capability> {
    CAPABILITY_MANAGER.lock().get_capabilities(pid).cloned()
}

pub fn check_capability(pid: u64, check_fn: fn(&Capability) -> Result<(), CapabilityError>) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, check_fn)
}

pub fn update_capabilities(pid: u64, capabilities: Capability) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().update_capabilities(pid, capabilities)
}

pub fn drop_capabilities(pid: u64, capability_mask: u32) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().drop_capabilities(pid, capability_mask)
}

pub fn check_memory_allocation(pid: u64) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, |c| c.check_memory_allocation())
}

pub fn check_process_creation(pid: u64) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, |c| c.check_process_creation())
}

pub fn check_io_access(pid: u64) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, |c| c.check_io_access())
}

pub fn check_network_access(pid: u64) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, |c| c.check_network_access())
}

pub fn check_filesystem_access(pid: u64) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, |c| c.check_filesystem_access())
}

pub fn check_graphics_access(pid: u64) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, |c| c.check_graphics_access())
}

pub fn check_storage_access(pid: u64) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, |c| c.check_storage_access())
}

pub fn check_kernel_modification(pid: u64) -> Result<(), CapabilityError> {
    CAPABILITY_MANAGER.lock().check_process_capability(pid, |c| c.check_kernel_modification())
}

pub struct Sandbox {
    pub pid: u64,
    pub capabilities: Capability,
    pub memory_limit: usize,
    pub cpu_limit: u64,
    pub network_filter: Option<NetworkFilter>,
    pub filesystem_jail: Option<FilesystemJail>,
}

pub struct NetworkFilter {
    pub allowed_ports: Vec<u16>,
    pub allowed_ips: Vec<[u8; 4]>,
    pub allowed_protocols: Vec<u8>,
}

pub struct FilesystemJail {
    pub root_path: String,
    pub allowed_paths: Vec<String>,
    pub read_only: bool,
}

impl Sandbox {
    pub fn new(pid: u64, capabilities: Capability) -> Self {
        Self {
            pid,
            capabilities,
            memory_limit: usize::MAX,
            cpu_limit: u64::MAX,
            network_filter: None,
            filesystem_jail: None,
        }
    }
    
    pub fn with_memory_limit(mut self, limit: usize) -> Self {
        self.memory_limit = limit;
        self
    }
    
    pub fn with_cpu_limit(mut self, limit: u64) -> Self {
        self.cpu_limit = limit;
        self
    }
    
    pub fn with_network_filter(mut self, filter: NetworkFilter) -> Self {
        self.network_filter = Some(filter);
        self
    }
    
    pub fn with_filesystem_jail(mut self, jail: FilesystemJail) -> Self {
        self.filesystem_jail = Some(jail);
        self
    }
    
    pub fn check_network_access(&self, ip: [u8; 4], port: u16, protocol: u8) -> Result<(), SandboxError> {
        if let Some(filter) = &self.network_filter {
            if !filter.allowed_ports.contains(&port) {
                return Err(SandboxError::NetworkPortDenied);
            }
            
            if !filter.allowed_ips.contains(&ip) {
                return Err(SandboxError::NetworkIpDenied);
            }
            
            if !filter.allowed_protocols.contains(&protocol) {
                return Err(SandboxError::NetworkProtocolDenied);
            }
        }
        
        Ok(())
    }
    
    pub fn check_filesystem_access(&self, path: &str, write: bool) -> Result<(), SandboxError> {
        if let Some(jail) = &self.filesystem_jail {
            if !path.starts_with(&jail.root_path) {
                return Err(SandboxError::FilesystemPathDenied);
            }
            
            if !jail.allowed_paths.iter().any(|p| path.starts_with(p)) {
                return Err(SandboxError::FilesystemPathDenied);
            }
            
            if write && jail.read_only {
                return Err(SandboxError::FilesystemReadOnly);
            }
        }
        
        Ok(())
    }
    
    pub fn check_memory_usage(&self, current_usage: usize) -> Result<(), SandboxError> {
        if current_usage > self.memory_limit {
            Err(SandboxError::MemoryLimitExceeded)
        } else {
            Ok(())
        }
    }
    
    pub fn check_cpu_usage(&self, current_usage: u64) -> Result<(), SandboxError> {
        if current_usage > self.cpu_limit {
            Err(SandboxError::CpuLimitExceeded)
        } else {
            Ok(())
        }
    }
}

#[derive(Debug)]
pub enum SandboxError {
    NetworkPortDenied,
    NetworkIpDenied,
    NetworkProtocolDenied,
    FilesystemPathDenied,
    FilesystemReadOnly,
    MemoryLimitExceeded,
    CpuLimitExceeded,
}

static SANDBOXES: Mutex<Vec<Sandbox>> = Mutex::new(Vec::new());

pub fn create_sandbox(sandbox: Sandbox) -> Result<(), SandboxError> {
    let mut sandboxes = SANDBOXES.lock();
    
    if sandboxes.iter().any(|s| s.pid == sandbox.pid) {
        return Err(SandboxError::NetworkPortDenied);
    }
    
    sandboxes.push(sandbox);
    Ok(())
}

pub fn get_sandbox(pid: u64) -> Option<Sandbox> {
    let sandboxes = SANDBOXES.lock();
    sandboxes.iter().find(|s| s.pid == pid).cloned()
}

pub fn check_sandbox_network(pid: u64, ip: [u8; 4], port: u16, protocol: u8) -> Result<(), SandboxError> {
    let sandboxes = SANDBOXES.lock();
    if let Some(sandbox) = sandboxes.iter().find(|s| s.pid == pid) {
        sandbox.check_network_access(ip, port, protocol)
    } else {
        Ok(())
    }
}

pub fn check_sandbox_filesystem(pid: u64, path: &str, write: bool) -> Result<(), SandboxError> {
    let sandboxes = SANDBOXES.lock();
    if let Some(sandbox) = sandboxes.iter().find(|s| s.pid == pid) {
        sandbox.check_filesystem_access(path, write)
    } else {
        Ok(())
    }
}