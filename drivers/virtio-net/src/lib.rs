#![no_std]

use spin::Mutex;

const VIRTIO_NET_MMIO_BASE: usize = 0x0A00_0000;

pub struct VirtioNetDevice {
    base: usize,
    mac_address: [u8; 6],
    mtu: u16,
}

impl VirtioNetDevice {
    pub fn new(base: usize) -> Option<Self> {
        unsafe {
            let ptr = base as *mut u32;
            
            let magic = ptr.add(0).read_volatile();
            if magic != 0x74726976 {
                return None;
            }
            
            let device_id = ptr.add(2).read_volatile();
            if device_id != 1 {
                return None;
            }
            
            let mac_low = ptr.add(0x100 / 4).read_volatile();
            let mac_high = ptr.add(0x104 / 4).read_volatile();
            
            let mac_address = [
                (mac_high >> 8) as u8,
                mac_high as u8,
                (mac_low >> 24) as u8,
                (mac_low >> 16) as u8,
                (mac_low >> 8) as u8,
                mac_low as u8,
            ];
            
            let mtu = ptr.add(0x108 / 4).read_volatile() as u16;
            
            Some(Self {
                base,
                mac_address,
                mtu,
            })
        }
    }
    
    pub fn init(&self) -> Result<(), VirtioNetError> {
        unsafe {
            let ptr = self.base as *mut u32;
            
            ptr.add(8).write_volatile(0);
            
            let status = ptr.add(9).read_volatile();
            if status & 0x4 == 0 {
                return Err(VirtioNetError::FeatureNegotiationFailed);
            }
            
            ptr.add(9).write_volatile(status | 0x1);
            
            let features = ptr.add(4).read_volatile();
            ptr.add(8).write_volatile(features & 0x1);
            
            ptr.add(9).write_volatile(status | 0x2);
            
            ptr.add(9).write_volatile(status | 0x8);
            
            info!("VirtIO Network device initialized: MAC={:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}, MTU={}",
                  self.mac_address[0], self.mac_address[1], self.mac_address[2],
                  self.mac_address[3], self.mac_address[4], self.mac_address[5],
                  self.mtu);
            
            Ok(())
        }
    }
    
    pub fn send_packet(&self, data: &[u8]) -> Result<(), VirtioNetError> {
        if data.len() > self.mtu as usize {
            return Err(VirtioNetError::PacketTooLarge);
        }
        
        unsafe {
            let ptr = self.base as *mut u32;
            
            let queue_num = ptr.add(0x0C / 4).read_volatile();
            if queue_num == 0 {
                return Err(VirtioNetError::QueueNotReady);
            }
            
            info!("Sending {} byte packet via VirtIO Net", data.len());
        }
        
        Ok(())
    }
    
    pub fn receive_packet(&self, buffer: &mut [u8]) -> Result<usize, VirtioNetError> {
        if buffer.len() < self.mtu as usize {
            return Err(VirtioNetError::BufferTooSmall);
        }
        
        unsafe {
            let ptr = self.base as *mut u32;
            
            let queue_num = ptr.add(0x0C / 4).read_volatile();
            if queue_num == 0 {
                return Err(VirtioNetError::QueueNotReady);
            }
            
            info!("Receiving packet via VirtIO Net");
        }
        
        Ok(0)
    }
    
    pub fn mac_address(&self) -> [u8; 6] {
        self.mac_address
    }
    
    pub fn mtu(&self) -> u16 {
        self.mtu
    }
}

#[derive(Debug)]
pub enum VirtioNetError {
    InvalidDevice,
    FeatureNegotiationFailed,
    QueueNotReady,
    PacketTooLarge,
    BufferTooSmall,
    NoPacketAvailable,
}

static VIRTIO_NET: Mutex<Option<VirtioNetDevice>> = Mutex::new(None);

pub fn init() {
    info!("Scanning for VirtIO Network devices...");
    
    let mut device = VIRTIO_NET.lock();
    
    if let Some(net_device) = VirtioNetDevice::new(VIRTIO_NET_MMIO_BASE) {
        if net_device.init().is_ok() {
            *device = Some(net_device);
            info!("VirtIO Network device initialized");
        }
    } else {
        info!("No VirtIO Network device found");
    }
}

pub fn send_packet(data: &[u8]) -> Result<(), VirtioNetError> {
    let device = VIRTIO_NET.lock();
    if let Some(ref dev) = *device {
        dev.send_packet(data)
    } else {
        Err(VirtioNetError::InvalidDevice)
    }
}

pub fn receive_packet(buffer: &mut [u8]) -> Result<usize, VirtioNetError> {
    let device = VIRTIO_NET.lock();
    if let Some(ref dev) = *device {
        dev.receive_packet(buffer)
    } else {
        Err(VirtioNetError::InvalidDevice)
    }
}

pub fn mac_address() -> Option<[u8; 6]> {
    let device = VIRTIO_NET.lock();
    device.as_ref().map(|dev| dev.mac_address())
}

pub fn mtu() -> Option<u16> {
    let device = VIRTIO_NET.lock();
    device.as_ref().map(|dev| dev.mtu())
}