use spin::Mutex;
use crate::proc::Process;
use crate::ipc::{create_channel, send_message, receive_message, message::Message, MessageType};

pub mod device;
pub mod manager;

static DRIVER_MANAGER: Mutex<DriverManager> = Mutex::new(DriverManager::new());

pub struct Driver {
    pub name: &'static str,
    pub process_id: u64,
    pub device_type: DeviceType,
    pub capabilities: DriverCapabilities,
    pub control_channel: Option<u32>,
}

#[derive(Debug, Clone, Copy)]
pub enum DeviceType {
    Char,
    Block,
    Network,
    Input,
    Display,
    Other,
}

pub struct DriverCapabilities {
    pub can_read: bool,
    pub can_write: bool,
    pub can_ioctl: bool,
    pub can_mmap: bool,
    pub interrupt_support: bool,
}

impl Driver {
    pub fn new(name: &'static str, process_id: u64, device_type: DeviceType) -> Self {
        Self {
            name,
            process_id,
            device_type,
            capabilities: DriverCapabilities {
                can_read: false,
                can_write: false,
                can_ioctl: false,
                can_mmap: false,
                interrupt_support: false,
            },
            control_channel: None,
        }
    }
    
    pub fn with_capabilities(mut self, capabilities: DriverCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }
    
    pub fn register(&mut self) -> Result<(), DriverError> {
        let mut manager = DRIVER_MANAGER.lock();
        manager.register_driver(self)
    }
    
    pub fn send_command(&self, command: DriverCommand) -> Result<DriverResponse, DriverError> {
        if let Some(channel_id) = self.control_channel {
            let msg = Message::new(0, self.process_id, MessageType::Data)
                .with_data([command as u64, 0, 0, 0]);
            
            send_message(channel_id, msg)?;
            
            let response = receive_message(channel_id)?;
            Ok(DriverResponse::from_message(response))
        } else {
            Err(DriverError::NotRegistered)
        }
    }
    
    pub fn read_sector(&self, sector: u64, buffer: &mut [u8]) -> Result<(), DriverError> {
        if !self.capabilities.can_read {
            return Err(DriverError::InvalidCommand);
        }
        
        if let Some(channel_id) = self.control_channel {
            let msg = Message::new(0, self.process_id, MessageType::Data)
                .with_data([DriverCommand::Read as u64, sector, buffer.as_ptr() as u64, buffer.len() as u64]);
            
            send_message(channel_id, msg)?;
            
            let response = receive_message(channel_id)?;
            let driver_response = DriverResponse::from_message(response);
            
            if driver_response.status == 0 {
                Ok(())
            } else {
                Err(DriverError::InvalidCommand)
            }
        } else {
            Err(DriverError::NotRegistered)
        }
    }
}

#[repr(u64)]
#[derive(Debug, Clone, Copy)]
pub enum DriverCommand {
    Init = 0,
    Read = 1,
    Write = 2,
    Ioctl = 3,
    Mmap = 4,
    Interrupt = 5,
    Shutdown = 6,
}

#[derive(Debug)]
pub struct DriverResponse {
    pub status: u64,
    pub data: [u64; 4],
}

impl DriverResponse {
    pub fn from_message(msg: Message) -> Self {
        Self {
            status: msg.data[0],
            data: msg.data,
        }
    }
    
    pub fn success() -> Self {
        Self {
            status: 0,
            data: [0; 4],
        }
    }
    
    pub fn error(code: u64) -> Self {
        Self {
            status: code,
            data: [0; 4],
        }
    }
}

#[derive(Debug)]
pub enum DriverError {
    AlreadyRegistered,
    NotRegistered,
    NoCapacity,
    IpcError(crate::ipc::IpcError),
    InvalidCommand,
}

impl From<crate::ipc::IpcError> for DriverError {
    fn from(err: crate::ipc::IpcError) -> Self {
        DriverError::IpcError(err)
    }
}

struct DriverManager {
    drivers: [Option<Driver>; 32],
    next_driver_id: u32,
}

impl DriverManager {
    const fn new() -> Self {
        Self {
            drivers: [const { None }; 32],
            next_driver_id: 1,
        }
    }
    
    fn register_driver(&mut self, driver: &mut Driver) -> Result<(), DriverError> {
        for slot in &mut self.drivers {
            if slot.is_none() {
                let channel_id = create_channel(0, driver.process_id)
                    .ok_or(DriverError::NoCapacity)?;
                
                driver.control_channel = Some(channel_id);
                *slot = Some(driver.clone());
                
                info!("Driver '{}' registered with PID {}", driver.name, driver.process_id);
                return Ok(());
            }
        }
        
        Err(DriverError::NoCapacity)
    }
    
    fn find_driver(&self, name: &str) -> Option<&Driver> {
        self.drivers.iter()
            .find(|d| d.as_ref().map(|drv| drv.name == name).unwrap_or(false))
            .and_then(|d| d.as_ref())
    }
    
    fn find_driver_by_type(&self, device_type: DeviceType) -> Option<&Driver> {
        self.drivers.iter()
            .find(|d| d.as_ref().map(|drv| drv.device_type == device_type).unwrap_or(false))
            .and_then(|d| d.as_ref())
    }
}

pub fn init() {
    info!("Driver framework initialized");
}

pub fn register_driver(driver: &mut Driver) -> Result<(), DriverError> {
    DRIVER_MANAGER.lock().register_driver(driver)
}

pub fn find_driver(name: &str) -> Option<Driver> {
    DRIVER_MANAGER.lock().find_driver(name).cloned()
}

pub fn find_driver_by_type(device_type: DeviceType) -> Option<Driver> {
    DRIVER_MANAGER.lock().find_driver_by_type(device_type).cloned()
}