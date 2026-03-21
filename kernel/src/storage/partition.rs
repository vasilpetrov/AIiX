use crate::storage::{Partition, PartitionType, StorageError};

pub struct PartitionTable {
    pub partitions: Vec<Partition>,
    pub gpt: bool,
}

impl PartitionTable {
    pub fn new() -> Self {
        Self {
            partitions: Vec::new(),
            gpt: false,
        }
    }
    
    pub fn parse_mbr(&mut self, mbr_data: &[u8]) -> Result<(), StorageError> {
        if mbr_data.len() < 512 {
            return Err(StorageError::InvalidPartition);
        }
        
        if mbr_data[510] != 0x55 || mbr_data[511] != 0xAA {
            return Err(StorageError::InvalidPartition);
        }
        
        self.gpt = false;
        self.partitions.clear();
        
        for i in 0..4 {
            let offset = 0x1BE + i * 16;
            
            let status = mbr_data[offset];
            let partition_type = mbr_data[offset + 4];
            
            if partition_type == 0 {
                continue;
            }
            
            let start_lba = u32::from_le_bytes([
                mbr_data[offset + 8],
                mbr_data[offset + 9],
                mbr_data[offset + 10],
                mbr_data[offset + 11],
            ]);
            
            let sector_count = u32::from_le_bytes([
                mbr_data[offset + 12],
                mbr_data[offset + 13],
                mbr_data[offset + 14],
                mbr_data[offset + 15],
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
            
            self.partitions.push(partition);
        }
        
        Ok(())
    }
    
    pub fn parse_gpt(&mut self, gpt_data: &[u8]) -> Result<(), StorageError> {
        if gpt_data.len() < 512 {
            return Err(StorageError::InvalidPartition);
        }
        
        let signature = &gpt_data[0..8];
        if signature != b"EFI PART" {
            return Err(StorageError::InvalidPartition);
        }
        
        self.gpt = true;
        self.partitions.clear();
        
        let partition_entry_size = u32::from_le_bytes([
            gpt_data[84], gpt_data[85], gpt_data[86], gpt_data[87]
        ]);
        
        let partition_entry_count = u32::from_le_bytes([
            gpt_data[80], gpt_data[81], gpt_data[82], gpt_data[83]
        ]);
        
        let partition_array_start = u64::from_le_bytes([
            gpt_data[72], gpt_data[73], gpt_data[74], gpt_data[75],
            gpt_data[76], gpt_data[77], gpt_data[78], gpt_data[79],
        ]);
        
        for i in 0..partition_entry_count {
            let offset = (partition_array_start * 512 + i as u64 * partition_entry_size as u64) as usize;
            
            if offset + 128 > gpt_data.len() {
                break;
            }
            
            let partition_type_guid = &gpt_data[offset..offset + 16];
            
            let start_lba = u64::from_le_bytes([
                gpt_data[offset + 32], gpt_data[offset + 33], gpt_data[offset + 34], gpt_data[offset + 35],
                gpt_data[offset + 36], gpt_data[offset + 37], gpt_data[offset + 38], gpt_data[offset + 39],
            ]);
            
            let end_lba = u64::from_le_bytes([
                gpt_data[offset + 40], gpt_data[offset + 41], gpt_data[offset + 42], gpt_data[offset + 43],
                gpt_data[offset + 44], gpt_data[offset + 45], gpt_data[offset + 46], gpt_data[offset + 47],
            ]);
            
            if start_lba == 0 && end_lba == 0 {
                continue;
            }
            
            let partition_type = match partition_type_guid {
                [0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11, 0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B] => PartitionType::EfiSystem,
                [0x0F, 0xC6, 0x3D, 0xAF, 0x84, 0x83, 0x47, 0x72, 0x8E, 0x79, 0x3D, 0x69, 0xD8, 0x47, 0x7D, 0xE4] => PartitionType::Linux,
                [0x06, 0x5A, 0xFD, 0x6D, 0xA4, 0xAB, 0x43, 0xC4, 0x84, 0xE5, 0x09, 0x33, 0xC8, 0x4B, 0x4F, 0x4F] => PartitionType::LinuxSwap,
                [0xE6, 0xD6, 0xD3, 0x79, 0xF5, 0x07, 0x40, 0x00, 0xB9, 0x6B, 0xB1, 0x4C, 0x6E, 0xFB, 0x55, 0x5F] => PartitionType::LinuxLvm,
                [0xA1, 0x9D, 0x88, 0x0F, 0x05, 0xFC, 0x4D, 0x3B, 0xA0, 0x06, 0x74, 0x3F, 0x0F, 0x84, 0x91, 0x1E] => PartitionType::LinuxRaid,
                _ => PartitionType::Unknown,
            };
            
            let partition = Partition {
                start_block: start_lba,
                block_count: end_lba - start_lba + 1,
                partition_type,
                filesystem: None,
            };
            
            self.partitions.push(partition);
        }
        
        Ok(())
    }
    
    pub fn find_partition_by_type(&self, partition_type: PartitionType) -> Option<&Partition> {
        self.partitions.iter().find(|p| p.partition_type == partition_type)
    }
    
    pub fn find_partition_by_offset(&self, offset: u64) -> Option<&Partition> {
        self.partitions.iter().find(|p| offset >= p.start_block && offset < p.start_block + p.block_count)
    }
    
    pub fn partition_count(&self) -> usize {
        self.partitions.len()
    }
    
    pub fn is_gpt(&self) -> bool {
        self.gpt
    }
}