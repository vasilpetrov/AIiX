#![no_std]

mod crc32c {
    const CRC32C_POLY: u32 = 0x82F63B78;
    
    static CRC32C_TABLE: [u32; 256] = {
        let mut table = [0u32; 256];
        let mut i = 0;
        while i < 256 {
            let mut crc = i as u32;
            let mut j = 0;
            while j < 8 {
                crc = if (crc & 1) == 1 {
                    (crc >> 1) ^ CRC32C_POLY
                } else {
                    crc >> 1
                };
                j += 1;
            }
            table[i] = crc;
            i += 1;
        }
        table
    };
    
    pub fn calculate(data: &[u8]) -> u32 {
        let mut crc = 0xFFFFFFFFu32;
        
        for &byte in data {
            let index = ((crc ^ byte as u32) & 0xFF) as usize;
            crc = (crc >> 8) ^ CRC32C_TABLE[index];
        }
        
        crc ^ 0xFFFFFFFF
    }
}

fn main() {
    println!("CRC32C of empty: {}", crc32c::calculate(b""));
    println!("CRC32C of '123456789': {:#x}", crc32c::calculate(b"123456789"));
}
