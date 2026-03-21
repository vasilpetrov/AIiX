#![no_std]

use spin::Mutex;

const VIRTIO_MMIO_BASE: usize = 0x0A00_0000;
const VIRTIO_MMIO_SIZE: usize = 0x200;

#[repr(u32)]
#[derive(Debug, Clone, Copy)]
pub enum VirtioDeviceType {
    Invalid = 0,
    Network = 1,
    Block = 2,
    Console = 3,
    Entropy = 4,
    Balloon = 5,
    IoMemory = 6,
    Rpmsg = 7,
    Scsi = 8,
    Transport9P = 9,
    Mac80211Wlan = 10,
    RprocSerial = 11,
    VirtioCAIF = 12,
    MemoryBalloon = 13,
    Gpu = 16,
    Timer = 17,
    Input = 18,
    Socket = 19,
    Crypto = 20,
    SignalDist = 21,
    Pstore = 22,
    IoMMU = 23,
    Memory = 24,
    Audio = 25,
    Fs = 26,
    Pmem = 27,
    Rpmb = 28,
    Mac80211Hwsim = 29,
    VideoEncoder = 30,
    VideoDecoder = 31,
    Scmi = 32,
    NitroSecureModule = 33,
    I2C = 34,
    SCMI = 35,
    Autopilot = 36,
}

pub struct VirtioMmioDevice {
    base: usize,
    device_type: VirtioDeviceType,
}

impl VirtioMmioDevice {
    pub fn new(base: usize) -> Option<Self> {
        unsafe {
            let ptr = base as *mut u32;
            
            let magic = ptr.add(0).read_volatile();
            if magic != 0x74726976 {
                return None;
            }
            
            let version = ptr.add(1).read_volatile();
            if version != 2 {
                return None;
            }
            
            let device_id = ptr.add(2).read_volatile();
            let device_type = match device_id {
                1 => VirtioDeviceType::Network,
                2 => VirtioDeviceType::Block,
                3 => VirtioDeviceType::Console,
                4 => VirtioDeviceType::Entropy,
                5 => VirtioDeviceType::Balloon,
                6 => VirtioDeviceType::IoMemory,
                7 => VirtioDeviceType::Rpmsg,
                8 => VirtioDeviceType::Scsi,
                9 => VirtioDeviceType::Transport9P,
                10 => VirtioDeviceType::Mac80211Wlan,
                11 => VirtioDeviceType::RprocSerial,
                12 => VirtioDeviceType::VirtioCAIF,
                13 => VirtioDeviceType::MemoryBalloon,
                16 => VirtioDeviceType::Gpu,
                17 => VirtioDeviceType::Timer,
                18 => VirtioDeviceType::Input,
                19 => VirtioDeviceType::Socket,
                20 => VirtioDeviceType::Crypto,
                21 => VirtioDeviceType::SignalDist,
                22 => VirtioDeviceType::Pstore,
                23 => VirtioDeviceType::IoMMU,
                24 => VirtioDeviceType::Memory,
                25 => VirtioDeviceType::Audio,
                26 => VirtioDeviceType::Fs,
                27 => VirtioDeviceType::Pmem,
                28 => VirtioDeviceType::Rpmb,
                29 => VirtioDeviceType::Mac80211Hwsim,
                30 => VirtioDeviceType::VideoEncoder,
                31 => VirtioDeviceType::VideoDecoder,
                32 => VirtioDeviceType::Scmi,
                33 => VirtioDeviceType::NitroSecureModule,
                34 => VirtioDeviceType::I2C,
                35 => VirtioDeviceType::SCMI,
                36 => VirtioDeviceType::Autopilot,
                _ => VirtioDeviceType::Invalid,
            };
            
            if device_type == VirtioDeviceType::Invalid {
                return None;
            }
            
            Some(Self { base, device_type })
        }
    }
    
    pub fn init(&self) -> Result<(), VirtioError> {
        unsafe {
            let ptr = self.base as *mut u32;
            
            ptr.add(8).write_volatile(0);
            
            let status = ptr.add(9).read_volatile();
            if status & 0x4 == 0 {
                return Err(VirtioError::FeatureNegotiationFailed);
            }
            
            ptr.add(9).write_volatile(status | 0x1);
            
            let features = ptr.add(4).read_volatile();
            ptr.add(8).write_volatile(features & 0x1);
            
            ptr.add(9).write_volatile(status | 0x2);
            
            ptr.add(9).write_volatile(status | 0x8);
            
            info!("VirtIO device {:?} initialized", self.device_type);
            Ok(())
        }
    }
    
    pub fn device_type(&self) -> VirtioDeviceType {
        self.device_type
    }
    
    pub fn read_config<T>(&self, offset: usize) -> T
    where
        T: From<u32>,
    {
        unsafe {
            let ptr = self.base as *mut u32;
            let config_ptr = ptr.add(0x100 / 4 + offset / 4);
            T::from(config_ptr.read_volatile())
        }
    }
    
    pub fn write_config<T>(&self, offset: usize, value: T)
    where
        T: Into<u32>,
    {
        unsafe {
            let ptr = self.base as *mut u32;
            let config_ptr = ptr.add(0x100 / 4 + offset / 4);
            config_ptr.write_volatile(value.into());
        }
    }
}

#[derive(Debug)]
pub enum VirtioError {
    InvalidDevice,
    FeatureNegotiationFailed,
    QueueSetupFailed,
    BufferTooSmall,
    DeviceBusy,
}

pub struct VirtioBlockDevice {
    device: VirtioMmioDevice,
    capacity: u64,
    block_size: u32,
}

impl VirtioBlockDevice {
    pub fn new(base: usize) -> Option<Self> {
        let device = VirtioMmioDevice::new(base)?;
        
        if device.device_type() != VirtioDeviceType::Block {
            return None;
        }
        
        let capacity = device.read_config::<u64>(0);
        let block_size = device.read_config::<u32>(8);
        
        Some(Self {
            device,
            capacity,
            block_size,
        })
    }
    
    pub fn init(&self) -> Result<(), VirtioError> {
        self.device.init()?;
        
        info!("VirtIO Block device: {} blocks of {} bytes", 
              self.capacity, self.block_size);
        
        Ok(())
    }
    
    pub fn read(&self, block: u64, buffer: &mut [u8]) -> Result<(), VirtioError> {
        if buffer.len() < self.block_size as usize {
            return Err(VirtioError::BufferTooSmall);
        }
        
        if block >= self.capacity {
            return Err(VirtioError::InvalidDevice);
        }
        
        info!("Reading block {} from VirtIO Block device", block);
        Ok(())
    }
    
    pub fn write(&self, block: u64, buffer: &[u8]) -> Result<(), VirtioError> {
        if buffer.len() < self.block_size as usize {
            return Err(VirtioError::BufferTooSmall);
        }
        
        if block >= self.capacity {
            return Err(VirtioError::InvalidDevice);
        }
        
        info!("Writing block {} to VirtIO Block device", block);
        Ok(())
    }
    
    pub fn capacity(&self) -> u64 {
        self.capacity
    }
    
    pub fn block_size(&self) -> u32 {
        self.block_size
    }
}

static VIRTIO_DEVICES: Mutex<Vec<VirtioMmioDevice>> = Mutex::new(Vec::new());
static VIRTIO_BLOCK: Mutex<Option<VirtioBlockDevice>> = Mutex::new(None);

pub fn init() {
    info!("Scanning for VirtIO devices...");
    
    let mut devices = VIRTIO_DEVICES.lock();
    let mut block = VIRTIO_BLOCK.lock();
    
    for i in 0..32 {
        let base = VIRTIO_MMIO_BASE + i * VIRTIO_MMIO_SIZE;
        
        if let Some(device) = VirtioMmioDevice::new(base) {
            info!("Found VirtIO device {:?} at 0x{:x}", device.device_type, base);
            
            if device.device_type == VirtioDeviceType::Block {
                if let Some(block_device) = VirtioBlockDevice::new(base) {
                    if block_device.init().is_ok() {
                        *block = Some(block_device);
                        info!("VirtIO Block device initialized");
                    }
                }
            }
            
            devices.push(device);
        }
    }
    
    info!("Found {} VirtIO devices", devices.len());
}

pub fn get_block_device() -> Option<&'static Mutex<Option<VirtioBlockDevice>>> {
    Some(&VIRTIO_BLOCK)
}

pub fn read_block(block: u64, buffer: &mut [u8]) -> Result<(), VirtioError> {
    let block_dev = VIRTIO_BLOCK.lock();
    if let Some(ref dev) = *block_dev {
        dev.read(block, buffer)
    } else {
        Err(VirtioError::InvalidDevice)
    }
}

pub fn write_block(block: u64, buffer: &[u8]) -> Result<(), VirtioError> {
    let block_dev = VIRTIO_BLOCK.lock();
    if let Some(ref dev) = *block_dev {
        dev.write(block, buffer)
    } else {
        Err(VirtioError::InvalidDevice)
    }
}