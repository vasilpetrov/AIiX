use spin::Mutex;
use crate::driver::{Driver, DeviceType, DriverError};

pub mod ethernet;
pub mod ip;
pub mod tcp;
pub mod udp;
pub mod socket;

static NETWORK_MANAGER: Mutex<NetworkManager> = Mutex::new(NetworkManager::new());

pub struct NetworkInterface {
    pub name: &'static str,
    pub driver: Option<Driver>,
    pub mac_address: [u8; 6],
    pub ip_address: [u8; 4],
    pub netmask: [u8; 4],
    pub gateway: [u8; 4],
    pub mtu: u16,
}

impl NetworkInterface {
    pub fn new(name: &'static str, mac: [u8; 6]) -> Self {
        Self {
            name,
            driver: None,
            mac_address: mac,
            ip_address: [0, 0, 0, 0],
            netmask: [0, 0, 0, 0],
            gateway: [0, 0, 0, 0],
            mtu: 1500,
        }
    }
    
    pub fn send_packet(&self, data: &[u8]) -> Result<(), NetworkError> {
        if let Some(ref driver) = self.driver {
            let response = driver.send_command(crate::driver::DriverCommand::Write)?;
            if response.status != 0 {
                return Err(NetworkError::DriverError(DriverError::IoError));
            }
            Ok(())
        } else {
            Err(NetworkError::NoInterface)
        }
    }
    
    pub fn receive_packet(&self, buffer: &mut [u8]) -> Result<usize, NetworkError> {
        if let Some(ref driver) = self.driver {
            let response = driver.send_command(crate::driver::DriverCommand::Read)?;
            if response.status != 0 {
                return Err(NetworkError::DriverError(DriverError::IoError));
            }
            Ok(0)
        } else {
            Err(NetworkError::NoInterface)
        }
    }
}

#[derive(Debug)]
pub enum NetworkError {
    NoInterface,
    InvalidPacket,
    BufferTooSmall,
    Timeout,
    ConnectionRefused,
    ConnectionReset,
    WouldBlock,
    DriverError(DriverError),
}

impl From<DriverError> for NetworkError {
    fn from(err: DriverError) -> Self {
        NetworkError::DriverError(err)
    }
}

struct NetworkManager {
    interfaces: [Option<NetworkInterface>; 4],
    default_interface: Option<usize>,
}

impl NetworkManager {
    const fn new() -> Self {
        Self {
            interfaces: [const { None }; 4],
            default_interface: None,
        }
    }
    
    fn register_interface(&mut self, interface: NetworkInterface) -> Result<usize, NetworkError> {
        for (i, slot) in self.interfaces.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(interface);
                
                if self.default_interface.is_none() {
                    self.default_interface = Some(i);
                }
                
                info!("Network interface '{}' registered", self.interfaces[i].as_ref().unwrap().name);
                return Ok(i);
            }
        }
        
        Err(NetworkError::NoInterface)
    }
    
    fn get_interface(&self, index: usize) -> Option<&NetworkInterface> {
        self.interfaces.get(index).and_then(|i| i.as_ref())
    }
    
    fn get_default_interface(&self) -> Option<&NetworkInterface> {
        self.default_interface.and_then(|i| self.get_interface(i))
    }
}

pub fn init() {
    info!("Network stack initialized");
}

pub fn register_interface(interface: NetworkInterface) -> Result<usize, NetworkError> {
    NETWORK_MANAGER.lock().register_interface(interface)
}

pub fn get_interface(index: usize) -> Option<NetworkInterface> {
    NETWORK_MANAGER.lock().get_interface(index).cloned()
}

pub fn get_default_interface() -> Option<NetworkInterface> {
    NETWORK_MANAGER.lock().get_default_interface().cloned()
}

pub fn send_packet(interface_index: usize, data: &[u8]) -> Result<(), NetworkError> {
    let manager = NETWORK_MANAGER.lock();
    let interface = manager.get_interface(interface_index).ok_or(NetworkError::NoInterface)?;
    interface.send_packet(data)
}

pub fn receive_packet(interface_index: usize, buffer: &mut [u8]) -> Result<usize, NetworkError> {
    let manager = NETWORK_MANAGER.lock();
    let interface = manager.get_interface(interface_index).ok_or(NetworkError::NoInterface)?;
    interface.receive_packet(buffer)
}