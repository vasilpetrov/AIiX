use crate::mm::{PhysicalAddress, VirtualAddress};

pub struct DeviceInfo {
    pub name: &'static str,
    pub device_type: DeviceType,
    pub mmio_base: Option<PhysicalAddress>,
    pub irq_number: Option<u32>,
    pub compatible: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub enum DeviceType {
    Uart,
    Timer,
    Gic,
    VirtioBlock,
    VirtioNetwork,
    VirtioConsole,
    Framebuffer,
    Keyboard,
    Mouse,
    Unknown,
}

pub trait DeviceDriver {
    fn probe(&self, info: &DeviceInfo) -> bool;
    fn init(&mut self) -> Result<(), DriverError>;
    fn read(&self, offset: usize, buffer: &mut [u8]) -> Result<usize, DriverError>;
    fn write(&self, offset: usize, buffer: &[u8]) -> Result<usize, DriverError>;
    fn ioctl(&self, request: u32, arg: usize) -> Result<usize, DriverError>;
    fn handle_interrupt(&self) -> Result<(), DriverError>;
    fn shutdown(&self) -> Result<(), DriverError>;
}

pub struct MmioRegion {
    pub base: PhysicalAddress,
    pub size: usize,
}

impl MmioRegion {
    pub fn map(&self) -> Result<VirtualAddress, DriverError> {
        let vaddr = VirtualAddress::new(self.base.as_usize() + 0xFFFF_8000_0000_0000);
        
        crate::arch::aarch64::mmu::map_page(
            vaddr,
            self.base,
            0x600 | 0xC
        ).map_err(|_| DriverError::MappingFailed)?;
        
        Ok(vaddr)
    }
}

pub struct InterruptHandler {
    pub irq_number: u32,
    pub handler: fn() -> (),
}

#[derive(Debug)]
pub enum DriverError {
    NotSupported,
    InvalidParameter,
    IoError,
    Timeout,
    NoMemory,
    Busy,
    MappingFailed,
    InterruptFailed,
}

pub struct DeviceTree {
    devices: &'static [DeviceInfo],
}

impl DeviceTree {
    pub const fn new(devices: &'static [DeviceInfo]) -> Self {
        Self { devices }
    }
    
    pub fn find_device(&self, device_type: DeviceType) -> Option<&DeviceInfo> {
        self.devices.iter().find(|dev| dev.device_type == device_type)
    }
    
    pub fn find_compatible(&self, compatible: &str) -> Option<&DeviceInfo> {
        self.devices.iter().find(|dev| dev.compatible.contains(&compatible))
    }
    
    pub fn enumerate_devices(&self) -> impl Iterator<Item = &DeviceInfo> {
        self.devices.iter()
    }
}

pub static VIRT_DEVICES: DeviceTree = DeviceTree::new(&[
    DeviceInfo {
        name: "PL011 UART",
        device_type: DeviceType::Uart,
        mmio_base: Some(PhysicalAddress::new(0x0900_0000)),
        irq_number: Some(33),
        compatible: &["arm,pl011", "arm,primecell"],
    },
    DeviceInfo {
        name: "ARM Generic Timer",
        device_type: DeviceType::Timer,
        mmio_base: None,
        irq_number: Some(27),
        compatible: &["arm,armv8-timer"],
    },
    DeviceInfo {
        name: "GICv2",
        device_type: DeviceType::Gic,
        mmio_base: Some(PhysicalAddress::new(0x0800_0000)),
        irq_number: None,
        compatible: &["arm,gic-400", "arm,cortex-a15-gic"],
    },
]);