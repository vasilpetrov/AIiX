use spin::Mutex;
use crate::driver::{Driver, DeviceType, DriverError};
use crate::fs::{FsError, FileSystem, FileSystemOps};

pub mod block;
pub mod partition;

static STORAGE_MANAGER: Mutex<StorageManager> = Mutex::new(StorageManager::new());

pub struct StorageDevice {
    pub name: &'static str,
    pub driver: Option<Driver>,
    pub device_type: StorageType,
    pub block_size: u32,
    pub total_blocks: u64,
    pub partitions: Vec<Partition>,
}

#[derive(Debug, Clone, Copy)]
pub enum StorageType {
    HardDisk,
    SolidState,
    Removable,
    Network,
    RamDisk,
}

pub struct Partition {
    pub start_block: u64,
    pub block_count: u64,
    pub partition_type: PartitionType,
    pub filesystem: Option<&'static dyn FileSystemOps>,
}

#[derive(Debug, Clone, Copy)]
pub enum PartitionType {
    Unknown,
    Fat12,
    Fat16,
    Fat32,
    Linux,
    LinuxSwap,
    LinuxLvm,
    LinuxRaid,
    Gpt,
    EfiSystem,
}

impl StorageDevice {
    pub fn new(name: &'static str, device_type: StorageType, block_size: u32, total_blocks: u64) -> Self {
        Self {
            name,
            driver: None,
            device_type,
            block_size,
            total_blocks,
            partitions: Vec::new(),
        }
    }
    
    pub fn read_blocks(&self, start_block: u64, buffer: &mut [u8]) -> Result<(), StorageError> {
        if let Some(ref driver) = self.driver {
            let response = driver.send_command(crate::driver::DriverCommand::Read)?;
            if response.status != 0 {
                return Err(StorageError::DriverError(DriverError::IoError));
            }
            Ok(())
        } else {
            Err(StorageError::NoDevice)
        }
    }
    
    pub fn write_blocks(&self, start_block: u64, buffer: &[u8]) -> Result<(), StorageError> {
        if let Some(ref driver) = self.driver {
            let response = driver.send_command(crate::driver::DriverCommand::Write)?;
            if response.status != 0 {
                return Err(StorageError::DriverError(DriverError::IoError));
            }
            Ok(())
        } else {
            Err(StorageError::NoDevice)
        }
    }
    
    pub fn add_partition(&mut self, partition: Partition) -> Result<(), StorageError> {
        let end_block = partition.start_block + partition.block_count;
        
        if end_block > self.total_blocks {
            return Err(StorageError::OutOfBounds);
        }
        
        for existing in &self.partitions {
            let existing_end = existing.start_block + existing.block_count;
            
            if (partition.start_block >= existing.start_block && partition.start_block < existing_end) ||
               (end_block > existing.start_block && end_block <= existing_end) ||
               (partition.start_block <= existing.start_block && end_block >= existing_end) {
                return Err(StorageError::Overlap);
            }
        }
        
        self.partitions.push(partition);
        Ok(())
    }
    
    pub fn capacity(&self) -> u64 {
        self.total_blocks * self.block_size as u64
    }
}

#[derive(Debug)]
pub enum StorageError {
    NoDevice,
    OutOfBounds,
    Overlap,
    InvalidPartition,
    ReadError,
    WriteError,
    DriverError(DriverError),
}

impl From<DriverError> for StorageError {
    fn from(err: DriverError) -> Self {
        StorageError::DriverError(err)
    }
}

impl From<StorageError> for FsError {
    fn from(err: StorageError) -> Self {
        match err {
            StorageError::ReadError => FsError::IoError,
            StorageError::WriteError => FsError::IoError,
            StorageError::NoDevice => FsError::IoError,
            StorageError::OutOfBounds => FsError::IoError,
            StorageError::Overlap => FsError::IoError,
            StorageError::InvalidPartition => FsError::IoError,
            StorageError::DriverError(_) => FsError::IoError,
        }
    }
}

struct StorageManager {
    devices: [Option<StorageDevice>; 8],
}

impl StorageManager {
    const fn new() -> Self {
        Self {
            devices: [const { None }; 8],
        }
    }
    
    fn register_device(&mut self, device: StorageDevice) -> Result<usize, StorageError> {
        for (i, slot) in self.devices.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(device);
                
                info!("Storage device '{}' registered ({} blocks of {} bytes, total: {} MB)",
                      self.devices[i].as_ref().unwrap().name,
                      self.devices[i].as_ref().unwrap().total_blocks,
                      self.devices[i].as_ref().unwrap().block_size,
                      self.devices[i].as_ref().unwrap().capacity() / (1024 * 1024));
                
                return Ok(i);
            }
        }
        
        Err(StorageError::NoDevice)
    }
    
    fn get_device(&self, index: usize) -> Option<&StorageDevice> {
        self.devices.get(index).and_then(|d| d.as_ref())
    }
    
    fn scan_partitions(&mut self, device_index: usize) -> Result<(), StorageError> {
        if let Some(device) = self.devices.get_mut(device_index).and_then(|d| d.as_mut()) {
            let mbr = [0u8; 512];
            
            if mbr[510] == 0x55 && mbr[511] == 0xAA {
                for i in 0..4 {
                    let offset = 0x1BE + i * 16;
                    let partition_type = mbr[offset + 4];
                    
                    if partition_type != 0 {
                        let start_lba = u32::from_le_bytes([
                            mbr[offset + 8],
                            mbr[offset + 9],
                            mbr[offset + 10],
                            mbr[offset + 11],
                        ]);
                        
                        let sector_count = u32::from_le_bytes([
                            mbr[offset + 12],
                            mbr[offset + 13],
                            mbr[offset + 14],
                            mbr[offset + 15],
                        ]);
                        
                        let partition_type = match partition_type {
                            0x01 => PartitionType::Fat12,
                            0x04 => PartitionType::Fat16,
                            0x05 => PartitionType::Extended,
                            0x06 => PartitionType::Fat16,
                            0x07 => PartitionType::Ntfs,
                            0x0B => PartitionType::Fat32,
                            0x0C => PartitionType::Fat32,
                            0x0E => PartitionType::Fat16,
                            0x0F => PartitionType::Extended,
                            0x82 => PartitionType::LinuxSwap,
                            0x83 => PartitionType::Linux,
                            0x8E => PartitionType::LinuxLvm,
                            0xFD => PartitionType::LinuxRaid,
                            0xEE => PartitionType::Gpt,
                            0xEF => PartitionType::EfiSystem,
                            _ => PartitionType::Unknown,
                        };
                        
                        let partition = Partition {
                            start_block: start_lba as u64,
                            block_count: sector_count as u64,
                            partition_type,
                            filesystem: None,
                        };
                        
                        if device.add_partition(partition).is_ok() {
                            info!("Found partition {}: type {:?}, blocks {}-{}",
                                  i, partition_type,
                                  start_lba, start_lba + sector_count - 1);
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
}

pub fn init() {
    info!("Storage subsystem initialized");
}

pub fn register_device(device: StorageDevice) -> Result<usize, StorageError> {
    STORAGE_MANAGER.lock().register_device(device)
}

pub fn get_device(index: usize) -> Option<StorageDevice> {
    STORAGE_MANAGER.lock().get_device(index).cloned()
}

pub fn scan_partitions(device_index: usize) -> Result<(), StorageError> {
    STORAGE_MANAGER.lock().scan_partitions(device_index)
}

pub fn read_blocks(device_index: usize, start_block: u64, buffer: &mut [u8]) -> Result<(), StorageError> {
    let manager = STORAGE_MANAGER.lock();
    let device = manager.get_device(device_index).ok_or(StorageError::NoDevice)?;
    device.read_blocks(start_block, buffer)
}

pub fn write_blocks(device_index: usize, start_block: u64, buffer: &[u8]) -> Result<(), StorageError> {
    let manager = STORAGE_MANAGER.lock();
    let device = manager.get_device(device_index).ok_or(StorageError::NoDevice)?;
    device.write_blocks(start_block, buffer)
}