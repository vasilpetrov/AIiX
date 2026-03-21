#![no_std]
#![no_main]

use libos::{println, exit};
use libc::{mmap, munmap, PROT_READ, PROT_WRITE, MAP_SHARED, MAP_ANONYMOUS};

const VIRTIO_NET_MMIO_BASE: usize = 0x0A00_0000;
const PAGE_SIZE: usize = 4096;

#[repr(C)]
struct VirtQueue {
    desc: *mut VirtqDesc,
    avail: *mut VirtqAvail,
    used: *mut VirtqUsed,
    num: u16,
    next_avail: u16,
    next_used: u16,
}

#[repr(C)]
struct VirtqDesc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}

#[repr(C)]
struct VirtqAvail {
    flags: u16,
    idx: u16,
    ring: [u16; 0],
}

#[repr(C)]
struct VirtqUsed {
    flags: u16,
    idx: u16,
    ring: [VirtqUsedElem; 0],
}

#[repr(C)]
struct VirtqUsedElem {
    id: u32,
    len: u32,
}

struct VirtioNetDevice {
    base: *mut u32,
    mac_address: [u8; 6],
    mtu: u16,
    rx_queue: VirtQueue,
    tx_queue: VirtQueue,
}

impl VirtioNetDevice {
    unsafe fn new() -> Option<Self> {
        // Map VirtIO MMIO region
        let base = mmap(
            VIRTIO_NET_MMIO_BASE as *mut u8,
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
        
        // Check device ID (1 = network)
        let device_id = base.add(2).read_volatile();
        if device_id != 1 {
            println!("Not a network device: {}", device_id);
            return None;
        }
        
        // Read MAC address
        let mac_low = base.add(0x100 / 4).read_volatile();
        let mac_high = base.add(0x104 / 4).read_volatile();
        
        let mac_address = [
            (mac_high >> 8) as u8,
            mac_high as u8,
            (mac_low >> 24) as u8,
            (mac_low >> 16) as u8,
            (mac_low >> 8) as u8,
            mac_low as u8,
        ];
        
        // Read MTU
        let mtu = base.add(0x108 / 4).read_volatile() as u16;
        
        println!("VirtIO Network Device found:");
        println!("  MAC: {:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", 
                mac_address[0], mac_address[1], mac_address[2],
                mac_address[3], mac_address[4], mac_address[5]);
        println!("  MTU: {}", mtu);
        
        // Initialize queues (simplified)
        let rx_queue = VirtQueue {
            desc: core::ptr::null_mut(),
            avail: core::ptr::null_mut(),
            used: core::ptr::null_mut(),
            num: 0,
            next_avail: 0,
            next_used: 0,
        };
        
        let tx_queue = VirtQueue {
            desc: core::ptr::null_mut(),
            avail: core::ptr::null_mut(),
            used: core::ptr::null_mut(),
            num: 0,
            next_avail: 0,
            next_used: 0,
        };
        
        Some(Self {
            base,
            mac_address,
            mtu,
            rx_queue,
            tx_queue,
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
            
            // Set queue size (simplified)
            self.base.add(0x10 / 4).write_volatile(256); // Queue size
            
            // In a real implementation, we would:
            // 1. Allocate descriptor tables
            // 2. Set up receive buffers
            // 3. Enable interrupts
            // 4. Start device
            
            println!("VirtIO network device initialized");
            Ok(())
        }
    }
    
    fn send_packet(&mut self, data: &[u8]) -> Result<(), &'static str> {
        if data.len() > self.mtu as usize {
            return Err("Packet too large");
        }
        
        // In a real implementation, we would:
        // 1. Get a descriptor from TX queue
        // 2. Copy packet data to descriptor
        // 3. Add descriptor to available ring
        // 4. Notify device
        
        println!("[NET] TX: {} bytes", data.len());
        
        // Simulate transmission
        if data.len() > 0 {
            println!("  First byte: 0x{:02x}", data[0]);
        }
        
        Ok(())
    }
    
    fn receive_packet(&mut self, buffer: &mut [u8]) -> Result<usize, &'static str> {
        // In a real implementation, we would:
        // 1. Check used ring for received packets
        // 2. Copy packet from descriptor to buffer
        // 3. Return descriptor to free pool
        
        // Simulate reception (no packets available)
        Err("No packets available")
    }
    
    fn get_mac_address(&self) -> [u8; 6] {
        self.mac_address
    }
    
    fn get_mtu(&self) -> u16 {
        self.mtu
    }
}

fn handle_command(device: &mut VirtioNetDevice, command: u64, arg1: u64, arg2: u64) -> (u64, [u64; 4]) {
    match command {
        0 => { // INIT
            match device.init() {
                Ok(_) => (0, [0; 4]),
                Err(e) => (1, [e.as_ptr() as u64, 0, 0, 0]),
            }
        }
        1 => { // SEND
            let buf = arg2 as *const u8;
            let len = arg1 as usize;
            
            let data = unsafe { core::slice::from_raw_parts(buf, len) };
            match device.send_packet(data) {
                Ok(_) => (0, [0; 4]),
                Err(e) => (1, [e.as_ptr() as u64, 0, 0, 0]),
            }
        }
        2 => { // RECEIVE
            let buf = arg2 as *mut u8;
            let len = arg1 as usize;
            
            let buffer = unsafe { core::slice::from_raw_parts_mut(buf, len) };
            match device.receive_packet(buffer) {
                Ok(bytes_received) => (bytes_received as u64, [0; 4]),
                Err(e) => (0xFFFFFFFF, [e.as_ptr() as u64, 0, 0, 0]),
            }
        }
        3 => { // GET_MAC
            let mac = device.get_mac_address();
            (0, [
                mac[0] as u64 | (mac[1] as u64) << 8 | (mac[2] as u64) << 16 | (mac[3] as u64) << 24,
                mac[4] as u64 | (mac[5] as u64) << 8,
                device.get_mtu() as u64,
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
    println!("VirtIO Network Driver starting...");
    
    let mut device = unsafe {
        match VirtioNetDevice::new() {
            Some(d) => d,
            None => {
                println!("No VirtIO network device found");
                exit(1);
            }
        }
    };
    
    match device.init() {
        Ok(_) => {
            println!("VirtIO Network Driver initialized successfully");
            
            // Main driver loop
            loop {
                // In a real driver, we would:
                // 1. Wait for IPC messages from kernel
                // 2. Process network commands
                // 3. Handle packet transmission/reception
                // 4. Send responses back
                
                // For now, just demonstrate functionality
                let mac = device.get_mac_address();
                println!("Network driver ready. MAC: {:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                        mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]);
                
                // Simple test: try to send a packet
                let test_packet = b"Hello from AIiX network driver!";
                if let Err(e) = device.send_packet(test_packet) {
                    println!("Failed to send test packet: {}", e);
                }
                
                // Sleep for a bit
                for _ in 0..10000000 {
                    core::hint::spin_loop();
                }
            }
        }
        Err(e) => {
            println!("Failed to initialize network device: {}", e);
            exit(1);
        }
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    println!("Network Driver panic: {}", info);
    exit(1);
}