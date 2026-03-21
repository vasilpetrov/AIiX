use crate::storage::{StorageDevice, StorageType, StorageError};

pub struct BlockCache {
    pub block_size: u32,
    pub cache_size: usize,
    pub entries: Vec<CacheEntry>,
}

struct CacheEntry {
    pub device_id: usize,
    pub block_number: u64,
    pub data: Vec<u8>,
    pub dirty: bool,
    pub last_access: u64,
}

impl BlockCache {
    pub fn new(block_size: u32, cache_size: usize) -> Self {
        Self {
            block_size,
            cache_size,
            entries: Vec::with_capacity(cache_size),
        }
    }
    
    pub fn read_block(&mut self, device_id: usize, block_number: u64, device: &StorageDevice) -> Result<&[u8], StorageError> {
        for entry in &mut self.entries {
            if entry.device_id == device_id && entry.block_number == block_number {
                entry.last_access += 1;
                return Ok(&entry.data);
            }
        }
        
        let mut data = vec![0u8; device.block_size as usize];
        device.read_blocks(block_number, &mut data)?;
        
        if self.entries.len() >= self.cache_size {
            let oldest_index = self.entries.iter()
                .enumerate()
                .min_by_key(|(_, e)| e.last_access)
                .map(|(i, _)| i)
                .unwrap_or(0);
            
            if self.entries[oldest_index].dirty {
                let entry = &self.entries[oldest_index];
                device.write_blocks(entry.block_number, &entry.data)?;
            }
            
            self.entries.remove(oldest_index);
        }
        
        self.entries.push(CacheEntry {
            device_id,
            block_number,
            data,
            dirty: false,
            last_access: 1,
        });
        
        Ok(&self.entries.last().unwrap().data)
    }
    
    pub fn write_block(&mut self, device_id: usize, block_number: u64, data: &[u8], device: &StorageDevice) -> Result<(), StorageError> {
        for entry in &mut self.entries {
            if entry.device_id == device_id && entry.block_number == block_number {
                entry.data.copy_from_slice(data);
                entry.dirty = true;
                entry.last_access += 1;
                return Ok(());
            }
        }
        
        device.write_blocks(block_number, data)?;
        
        if self.entries.len() >= self.cache_size {
            let oldest_index = self.entries.iter()
                .enumerate()
                .min_by_key(|(_, e)| e.last_access)
                .map(|(i, _)| i)
                .unwrap_or(0);
            
            if self.entries[oldest_index].dirty {
                let entry = &self.entries[oldest_index];
                device.write_blocks(entry.block_number, &entry.data)?;
            }
            
            self.entries.remove(oldest_index);
        }
        
        self.entries.push(CacheEntry {
            device_id,
            block_number,
            data: data.to_vec(),
            dirty: false,
            last_access: 1,
        });
        
        Ok(())
    }
    
    pub fn flush(&mut self, device: &StorageDevice) -> Result<(), StorageError> {
        for entry in &mut self.entries {
            if entry.dirty {
                device.write_blocks(entry.block_number, &entry.data)?;
                entry.dirty = false;
            }
        }
        
        Ok(())
    }
}

pub struct BlockAllocator {
    pub bitmap: Vec<u64>,
    pub total_blocks: u64,
    pub free_blocks: u64,
}

impl BlockAllocator {
    pub fn new(total_blocks: u64) -> Self {
        let bitmap_size = ((total_blocks + 63) / 64) as usize;
        
        Self {
            bitmap: vec![0; bitmap_size],
            total_blocks,
            free_blocks: total_blocks,
        }
    }
    
    pub fn allocate(&mut self, count: u64) -> Option<u64> {
        if count > self.free_blocks {
            return None;
        }
        
        for start_block in 0..self.total_blocks - count + 1 {
            if self.is_range_free(start_block, count) {
                self.mark_range(start_block, count, true);
                self.free_blocks -= count;
                return Some(start_block);
            }
        }
        
        None
    }
    
    pub fn free(&mut self, start_block: u64, count: u64) {
        if start_block + count > self.total_blocks {
            return;
        }
        
        self.mark_range(start_block, count, false);
        self.free_blocks += count;
    }
    
    pub fn is_allocated(&self, block: u64) -> bool {
        if block >= self.total_blocks {
            return false;
        }
        
        let word = block / 64;
        let bit = block % 64;
        
        (self.bitmap[word as usize] >> bit) & 1 != 0
    }
    
    fn is_range_free(&self, start_block: u64, count: u64) -> bool {
        for i in 0..count {
            if self.is_allocated(start_block + i) {
                return false;
            }
        }
        
        true
    }
    
    fn mark_range(&mut self, start_block: u64, count: u64, allocated: bool) {
        for i in 0..count {
            let block = start_block + i;
            let word = block / 64;
            let bit = block % 64;
            
            if allocated {
                self.bitmap[word as usize] |= 1 << bit;
            } else {
                self.bitmap[word as usize] &= !(1 << bit);
            }
        }
    }
    
    pub fn free_count(&self) -> u64 {
        self.free_blocks
    }
    
    pub fn used_count(&self) -> u64 {
        self.total_blocks - self.free_blocks
    }
}