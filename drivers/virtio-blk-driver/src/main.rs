#![no_std]
#![no_main]

use libos::{println, exit};
use libc::{mmap, munmap, PROT_READ, PROT_WRITE, MAP_SHARED, MAP_ANONYMOUS};

const VIRTIO_BLK_MMIO_BASE: usize = 0x0A00_1000;
const PAGE_SIZE: usize = 4096;
const SECTOR_SIZE: usize = 512;

#[repr(C)]
struct VirtioBlkConfig {
    capacity: u64,
    size_max: u32,
    seg_max: u32,
    geometry: VirtioBlkGeometry,
    blk_size: u32,
    topology: VirtioBlkTopology,
    writeback: u8,
    unused: [u8; 3],
    max_discard_sectors: u32,
    max_discard_seg: u32,
    discard_sector_alignment: u32,
    max_write_zeroes_sectors: u32,
    max_write_zeroes_seg: u32,
    write_zeroes_may_unmap: u8,
    unused1: [u8; 3],
}

#[repr(C)]
struct VirtioBlkGeometry {
    cylinders: u16,
    heads: u8,
    sectors: u8,
}

#[repr(C)]
struct VirtioBlkTopology {
    physical_block_exp: u8,
    alignment_offset: u8,
    min_io_size: u16,
    opt_io_size: u32,
}

#[repr(C)]
struct VirtioBlkReq {
    type_: u32,
    reserved: u32,
    sector: u64,
    data: [u8; 0],
    status: u8,
}

struct VirtioBlkDevice {
    base: *mut u32,
    capacity: u64,
    sector_size: u32,
}

impl VirtioBlkDevice {
    unsafe fn new() -> Option<Self> {
        // Map VirtIO MMIO region
        let base = mmap(
            VIRTIO_BLK_MMIO_BASE as *mut u8,
            PAGE_SIZE * 2,
            PROT_READ | PROT_WRITE,
            MAP_SHARED | MAP_ANONYMOUS,
            -1,
            0,
        ) as *mut u32;
        
        if base.is_null() {
            return None;
        }
        
        // Check VirtIO magic
        let magic = base.add(0).read_volatile();
        if magic != 0x74726976 {
            println!("Invalid VirtIO magic: 0x{:x}", magic);
            return None;
        }
        
        // Check device ID (2 = block)
        let device_id = base.add(2).read_volatile();
        if device_id != 2 {
            println!("Not a block device: {}", device_id);
            return None;
        }
        
        // Read capacity from config space
        let capacity_low = base.add(0x100 / 4).read_volatile();
        let capacity_high = base.add(0x104 / 4).read_volatile();
        let capacity = ((capacity_high as u64) << 32) | (capacity_low as u64);
        
        // Read block size (usually 512)
        let blk_size = base.add(0x10C / 4).read_volatile();
        
        println!("VirtIO Block Device found:");
        println!("  Capacity: {} sectors ({} MB)", 
                capacity, capacity * SECTOR_SIZE as u64 / 1024 / 1024);
        println!("  Block size: {} bytes", blk_size);
        
        Some(Self {
            base,
            capacity,
            sector_size: blk_size,
        })
    }
    
    fn init(&mut self) -> Result<(), &'static str> {
        unsafe {
            // Reset device
            self.base.add(0).write_volatile(0);
            
            // Acknowledge device
            self.base.add(0).write_volatile(1);
            
            // Set driver
            self.base.add(0).write_volatile(2);
            
            // Read feature bits
            let features = self.base.add(4).read_volatile();
            println!("Device features: 0x{:x}", features);
            
            // Write feature bits (accept all)
            self.base.add(8).write_volatile(features);
            
            // Set driver OK
            self.base.add(0).write_volatile(8);
            
            println!("VirtIO block device initialized");
            Ok(())
        }
    }
    
    fn read_sector(&mut self, sector: u64, buffer: &mut [u8]) -> Result<(), &'static str> {
        if sector >= self.capacity {
            return Err("Sector out of range");
        }
        
        if buffer.len() < SECTOR_SIZE {
            return Err("Buffer too small");
        }
        
        // In a real implementation, we would:
        // 1. Prepare request descriptor
        // 2. Submit to device queue
        // 3. Wait for completion
        // 4. Copy data from descriptor
        
        println!("[BLK] READ sector {} ({} bytes)", sector, buffer.len());
        
        // Simulate read (fill with pattern)
        for i in 0..buffer.len() {
            buffer[i] = ((sector as usize + i) & 0xFF) as u8;
        }
        
        Ok(())
    }
    
    fn write_sector(&mut self, sector: u64, data: &[u8]) -> Result<(), &'static str> {
        if sector >= self.capacity {
            return Err("Sector out of range");
        }
        
        if data.len() > SECTOR_SIZE {
            return Err("Data too large for sector");
        }
        
        // In a real implementation, we would:
        // 1. Prepare request descriptor with data
        // 2. Submit to device queue
        // 3. Wait for completion
        
        println!("[BLK] WRITE sector {} ({} bytes)", sector, data.len());
        
        if data.len() > 0 {
            println!("  First byte: 0x{:02x}", data[0]);
        }
        
        Ok(())
    }
    
    fn get_capacity(&self) -> u64 {
        self.capacity
    }
    
    fn get_sector_size(&self) -> u32 {
        self.sector_size
    }
}

fn handle_command(device: &mut VirtioBlkDevice, command: u64, arg1: u64, arg2: u64) -> (u64, [u64; 4]) {
    match command {
        0 => { // INIT
            match device.init() {
                Ok(_) => (0, [0; 4]),
                Err(e) => (1, [e.as_ptr() as u64, 0, 0, 0]),
            }
        }
        1 => { // READ
            let sector = arg1;
            let buf = arg2 as *mut u8;
            let len = SECTOR_SIZE;
            
            let buffer = unsafe { core::slice::from_raw_parts_mut(buf, len) };
            match device.read_sector(sector, buffer) {
                Ok(_) => (0, [0; 4]),
                Err(e) => (1, [e.as_ptr() as u64, 0, 0, 0]),
            }
        }
        2 => { // WRITE
            let sector = arg1;
            let buf = arg2 as *const u8;
            let len = SECTOR_SIZE;
            
            let data = unsafe { core::slice::from_raw_parts(buf, len) };
            match device.write_sector(sector, data) {
                Ok(_) => (0, [0; 4]),
                Err(e) => (1, [e.as_ptr() as u64, 0, 0, 0]),
            }
        }
        3 => { // GET_INFO
            (0, [
                device.get_capacity(),
                device.get_sector_size() as u64,
                SECTOR_SIZE as u64,
                0
            ])
        }
        _ => {
            (1, [0; 4]) // Error: unknown command
        }
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("VirtIO Block Driver starting...");
    
    let mut device = unsafe {
        match VirtioBlkDevice::new() {
            Some(d) => d,
            None => {
                println!("No VirtIO block device found");
                exit(1);
            }
        }
    };
    
    match device.init() {
        Ok(_) => {
            println!("VirtIO Block Driver initialized successfully");
            println!("Capacity: {} sectors ({} MB)", 
                    device.get_capacity(),
                    device.get_capacity() * SECTOR_SIZE as u64 / 1024 / 1024);
            
            // Main driver loop
            loop {
                // In a real driver, we would:
                // 1. Wait for IPC messages from kernel
                // 2. Process block I/O requests
                // 3. Handle read/write operations
                // 4. Send responses back
                
                // For now, just demonstrate functionality
                println!("Block driver ready. Capacity: {} MB",
                        device.get_capacity() * SECTOR_SIZE as u64 / 1024 / 1024);
                
                // Simple test: try to read first sector
                let mut buffer = [0u8; SECTOR_SIZE];
                if let Err(e) = device.read_sector(0, &mut buffer) {
                    println!("Failed to read sector 0: {}", e);
                } else {
                    println!("Read sector 0 successfully");
                    println!("  First 16 bytes: {:02x?}", &buffer[0..16]);
                }
                
                // Sleep for a bit
                for _ in 0..10000000 {
                    core::hint::spin_loop();
                }
            }
        }
        Err(e) => {
            println!("Failed to initialize block device: {}", e);
            exit(1);
        }
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("Block Driver panic: {}", info);
    exit(1);
}