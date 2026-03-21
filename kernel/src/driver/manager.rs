use spin::Mutex;
use crate::driver::{Driver, DeviceType, DriverError};
use crate::proc::{create_process, get_process};
use crate::ipc::{create_channel, send_message, receive_message, message::Message, MessageType};

static DEVICE_MANAGER: Mutex<DeviceManager> = Mutex::new(DeviceManager::new());

struct DeviceManager {
    drivers: [Option<Driver>; 16],
    device_map: [Option<u32>; 64],
}

impl DeviceManager {
    const fn new() -> Self {
        Self {
            drivers: [const { None }; 16],
            device_map: [const { None }; 64],
        }
    }
    
    fn register_device(&mut self, device_type: DeviceType, driver_id: u32) -> Result<(), DriverError> {
        for slot in &mut self.device_map {
            if slot.is_none() {
                *slot = Some(driver_id);
                info!("Device type {:?} registered with driver {}", device_type, driver_id);
                return Ok(());
            }
        }
        
        Err(DriverError::NoCapacity)
    }
    
    fn get_driver_for_device(&self, device_type: DeviceType) -> Option<&Driver> {
        self.device_map.iter()
            .find(|&&id| id == Some(device_type as u32))
            .and_then(|&id| {
                id.and_then(|id| self.drivers.get(id as usize).and_then(|d| d.as_ref()))
            })
    }
    
    fn load_driver(&mut self, name: &str) -> Result<(), DriverError> {
        if self.find_driver(name).is_some() {
            return Err(DriverError::AlreadyRegistered);
        }
        
        let driver_pid = create_process().ok_or(DriverError::NoCapacity)?;
        
        let mut driver = Driver::new(name, driver_pid, DeviceType::Char);
        
        match name {
            "uart" => {
                driver.device_type = DeviceType::Uart;
                driver.capabilities.can_read = true;
                driver.capabilities.can_write = true;
                driver.capabilities.interrupt_support = true;
            }
            "timer" => {
                driver.device_type = DeviceType::Timer;
                driver.capabilities.can_read = true;
                driver.capabilities.interrupt_support = true;
            }
            _ => return Err(DriverError::NotSupported),
        }
        
        driver.register()?;
        
        for slot in &mut self.drivers {
            if slot.is_none() {
                *slot = Some(driver);
                break;
            }
        }
        
        self.register_device(driver.device_type, driver_pid as u32)?;
        
        info!("Driver '{}' loaded with PID {}", name, driver_pid);
        Ok(())
    }
    
    fn find_driver(&self, name: &str) -> Option<&Driver> {
        self.drivers.iter()
            .find(|d| d.as_ref().map(|drv| drv.name == name).unwrap_or(false))
            .and_then(|d| d.as_ref())
    }
}

pub fn init() {
    info!("Device manager initialized");
    
    let mut manager = DEVICE_MANAGER.lock();
    
    if manager.load_driver("uart").is_ok() {
        info!("UART driver loaded");
    }
    
    if manager.load_driver("timer").is_ok() {
        info!("Timer driver loaded");
    }
}

pub fn register_device(device_type: DeviceType, driver_id: u32) -> Result<(), DriverError> {
    DEVICE_MANAGER.lock().register_device(device_type, driver_id)
}

pub fn get_driver_for_device(device_type: DeviceType) -> Option<Driver> {
    DEVICE_MANAGER.lock().get_driver_for_device(device_type).cloned()
}

pub fn load_driver(name: &str) -> Result<(), DriverError> {
    DEVICE_MANAGER.lock().load_driver(name)
}

pub fn find_driver(name: &str) -> Option<Driver> {
    DEVICE_MANAGER.lock().find_driver(name).cloned()
}