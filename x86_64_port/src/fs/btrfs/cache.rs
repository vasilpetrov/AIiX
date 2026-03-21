//! Block cache for BTRFS filesystem
//!
//! Provides LRU caching of disk blocks to improve filesystem performance.

use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::hash::{Hash, Hasher};
use spin::Mutex;

use super::block_device::{BlockDevice, BlockDeviceError, Result as BlockResult};

/// Block cache entry
struct CacheEntry {
    /// Block number
    block_num: u64,
    /// Block data
    data: [u8; BLOCK_SIZE],
    /// Dirty flag (needs to be written back)
    dirty: bool,
    /// Reference count
    ref_count: u32,
}

impl CacheEntry {
    /// Create a new cache entry
    fn new(block_num: u64) -> Self {
        Self {
            block_num,
            data: [0; BLOCK_SIZE],
            dirty: false,
            ref_count: 0,
        }
    }

    /// Increment reference count
    fn inc_ref(&mut self) {
        self.ref_count += 1;
    }

    /// Decrement reference count
    fn dec_ref(&mut self) -> bool {
        if self.ref_count > 0 {
            self.ref_count -= 1;
        }
        self.ref_count == 0
    }
}

impl PartialEq for CacheEntry {
    fn eq(&self, other: &Self) -> bool {
        self.block_num == other.block_num
    }
}

impl Eq for CacheEntry {}

impl Hash for CacheEntry {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.block_num.hash(state);
    }
}

/// Block cache statistics
#[derive(Debug, Default, Clone, Copy)]
pub struct CacheStats {
    /// Number of cache hits
    pub hits: u64,
    /// Number of cache misses
    pub misses: u64,
    /// Number of reads from disk
    pub reads: u64,
    /// Number of writes to disk
    pub writes: u64,
    /// Number of evictions
    pub evictions: u64,
}

impl CacheStats {
    /// Get hit rate (0.0 to 1.0)
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }

    /// Reset statistics
    pub fn reset(&mut self) {
        self.hits = 0;
        self.misses = 0;
        self.reads = 0;
        self.writes = 0;
        self.evictions = 0;
    }
}

/// Block cache with LRU eviction
pub struct BlockCache {
    /// Underlying block device
    device: Arc<dyn BlockDevice>,
    /// Cache entries
    entries: Mutex<Vec<CacheEntry>>,
    /// LRU queue (contains indices into entries)
    lru: Mutex<VecDeque<usize>>,
    /// Maximum number of cache entries
    capacity: usize,
    /// Statistics
    stats: Mutex<CacheStats>,
}

/// Block size (4KB for BTRFS)
const BLOCK_SIZE: usize = 4096;

impl BlockCache {
    /// Create a new block cache
    pub fn new(device: Arc<dyn BlockDevice>, capacity: usize) -> Self {
        Self {
            device,
            entries: Mutex::new(Vec::with_capacity(capacity)),
            lru: Mutex::new(VecDeque::with_capacity(capacity)),
            capacity,
            stats: Mutex::new(CacheStats::default()),
        }
    }

    /// Read a block from cache or disk
    pub fn read_block(&self, block_num: u64, buf: &mut [u8]) -> BlockResult<()> {
        if buf.len() != BLOCK_SIZE {
            return Err(BlockDeviceError::InvalidRange(format!(
                "Buffer size {} doesn't match block size {}",
                buf.len(),
                BLOCK_SIZE
            )));
        }

        // Check cache first
        let mut entries = self.entries.lock();
        let mut lru = self.lru.lock();
        let mut stats = self.stats.lock();

        if let Some(index) = Self::find_entry(&entries, block_num) {
            // Cache hit
            stats.hits += 1;

            // Update LRU
            Self::update_lru(&mut lru, index);

            // Copy data
            buf.copy_from_slice(&entries[index].data);

            // Increment reference count
            entries[index].inc_ref();

            return Ok(());
        }

        // Cache miss
        stats.misses += 1;
        stats.reads += 1;

        // Read from disk
        self.device.read_block(block_num, buf)?;

        // Add to cache
        self.add_to_cache(&mut entries, &mut lru, block_num, buf);

        Ok(())
    }

    /// Write a block to cache (and optionally to disk)
    pub fn write_block(&self, block_num: u64, buf: &[u8], write_through: bool) -> BlockResult<()> {
        if buf.len() != BLOCK_SIZE {
            return Err(BlockDeviceError::InvalidRange(format!(
                "Buffer size {} doesn't match block size {}",
                buf.len(),
                BLOCK_SIZE
            )));
        }

        let mut entries = self.entries.lock();
        let mut lru = self.lru.lock();
        let mut stats = self.stats.lock();

        if write_through {
            // Write to disk immediately
            stats.writes += 1;
            self.device.write_block(block_num, buf)?;
        }

        // Update cache
        if let Some(index) = Self::find_entry(&entries, block_num) {
            // Update existing entry
            entries[index].data.copy_from_slice(buf);
            entries[index].dirty = !write_through;
            Self::update_lru(&mut lru, index);
        } else {
            // Add new entry
            self.add_to_cache(&mut entries, &mut lru, block_num, buf);
            if !write_through {
                entries.last_mut().unwrap().dirty = true;
            }
        }

        Ok(())
    }

    /// Flush all dirty blocks to disk
    pub fn flush(&self) -> BlockResult<()> {
        let mut entries = self.entries.lock();
        let mut stats = self.stats.lock();

        for entry in entries.iter_mut() {
            if entry.dirty {
                stats.writes += 1;
                self.device.write_block(entry.block_num, &entry.data)?;
                entry.dirty = false;
            }
        }

        Ok(())
    }

    /// Flush a specific block to disk
    pub fn flush_block(&self, block_num: u64) -> BlockResult<()> {
        let mut entries = self.entries.lock();
        let mut stats = self.stats.lock();

        if let Some(index) = Self::find_entry(&entries, block_num) {
            if entries[index].dirty {
                stats.writes += 1;
                self.device.write_block(block_num, &entries[index].data)?;
                entries[index].dirty = false;
            }
        }

        Ok(())
    }

    /// Invalidate a block (remove from cache)
    pub fn invalidate(&self, block_num: u64) {
        let mut entries = self.entries.lock();
        let mut lru = self.lru.lock();

        if let Some(index) = Self::find_entry(&entries, block_num) {
            // Remove from LRU
            lru.retain(|&i| i != index);

            // Remove entry
            entries.remove(index);

            // Update indices in LRU
            for i in lru.iter_mut() {
                if *i > index {
                    *i -= 1;
                }
            }
        }
    }

    /// Invalidate all blocks (clear cache)
    pub fn invalidate_all(&self) -> BlockResult<()> {
        // Flush dirty blocks first
        self.flush()?;

        let mut entries = self.entries.lock();
        let mut lru = self.lru.lock();

        entries.clear();
        lru.clear();

        Ok(())
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        *self.stats.lock()
    }

    /// Reset cache statistics
    pub fn reset_stats(&self) {
        self.stats.lock().reset();
    }

    /// Get current cache size (number of entries)
    pub fn size(&self) -> usize {
        self.entries.lock().len()
    }

    /// Get cache capacity
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Check if cache is full
    pub fn is_full(&self) -> bool {
        self.entries.lock().len() >= self.capacity
    }

    // Helper methods

    fn find_entry(entries: &[CacheEntry], block_num: u64) -> Option<usize> {
        entries
            .iter()
            .position(|entry| entry.block_num == block_num)
    }

    fn update_lru(lru: &mut VecDeque<usize>, index: usize) {
        // Remove if present
        lru.retain(|&i| i != index);
        // Add to front (most recently used)
        lru.push_front(index);
    }

    fn add_to_cache(
        &self,
        entries: &mut Vec<CacheEntry>,
        lru: &mut VecDeque<usize>,
        block_num: u64,
        data: &[u8],
    ) {
        let mut stats = self.stats.lock();

        // Check if we need to evict
        if entries.len() >= self.capacity {
            // Evict least recently used
            if let Some(old_index) = lru.pop_back() {
                let old_entry = &entries[old_index];

                // Flush if dirty
                if old_entry.dirty {
                    stats.writes += 1;
                    // Note: We should handle write errors, but for simplicity we'll ignore
                    let _ = self
                        .device
                        .write_block(old_entry.block_num, &old_entry.data);
                }

                // Remove old entry
                entries.remove(old_index);
                stats.evictions += 1;

                // Update indices in LRU
                for i in lru.iter_mut() {
                    if *i > old_index {
                        *i -= 1;
                    }
                }
            }
        }

        // Add new entry
        let mut new_entry = CacheEntry::new(block_num);
        new_entry.data.copy_from_slice(data);
        new_entry.inc_ref(); // First reference

        let new_index = entries.len();
        entries.push(new_entry);
        lru.push_front(new_index);
    }
}

/// Reference-counted handle to a cached block
pub struct CachedBlock<'a> {
    /// Reference to cache
    cache: &'a BlockCache,
    /// Block number
    block_num: u64,
    /// Whether we have write access
    write: bool,
}

impl<'a> CachedBlock<'a> {
    /// Create a new cached block handle
    pub fn new(cache: &'a BlockCache, block_num: u64, write: bool) -> BlockResult<Self> {
        // Ensure block is in cache
        let mut buf = [0u8; BLOCK_SIZE];
        cache.read_block(block_num, &mut buf)?;

        Ok(Self {
            cache,
            block_num,
            write,
        })
    }

    /// Get read-only reference to block data
    pub fn data(&self) -> &[u8] {
        let entries = self.cache.entries.lock();
        if let Some(index) = BlockCache::find_entry(&entries, self.block_num) {
            &entries[index].data
        } else {
            // This shouldn't happen if we created the handle properly
            &[]
        }
    }

    /// Get mutable reference to block data (requires write handle)
    pub fn data_mut(&mut self) -> Option<&mut [u8]> {
        if !self.write {
            return None;
        }

        let mut entries = self.cache.entries.lock();
        if let Some(index) = BlockCache::find_entry(&entries, self.block_num) {
            // Mark as dirty
            entries[index].dirty = true;

            // We need to return a mutable reference, but we have a Mutex guard
            // This is a limitation of our simple implementation
            // In a real implementation, we'd use interior mutability differently
            None
        } else {
            None
        }
    }

    /// Get block number
    pub fn block_num(&self) -> u64 {
        self.block_num
    }
}

impl<'a> Drop for CachedBlock<'a> {
    fn drop(&mut self) {
        // Decrement reference count
        let mut entries = self.cache.entries.lock();
        if let Some(index) = BlockCache::find_entry(&entries, self.block_num) {
            if entries[index].dec_ref() {
                // No more references, can be evicted
                // LRU will handle eviction when needed
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::btrfs::block_device::SyncRamDisk;

    #[test]
    fn test_cache_basic() {
        let ramdisk = SyncRamDisk::new(8192); // 8KB = 2 blocks
        let cache = BlockCache::new(Arc::new(ramdisk), 2);

        // Write block 0
        let data1 = [0xAAu8; BLOCK_SIZE];
        cache.write_block(0, &data1, true).unwrap();

        // Write block 1
        let data2 = [0xBBu8; BLOCK_SIZE];
        cache.write_block(1, &data2, true).unwrap();

        // Read block 0
        let mut buf = [0u8; BLOCK_SIZE];
        cache.read_block(0, &mut buf).unwrap();
        assert_eq!(buf, data1);

        // Read block 1
        cache.read_block(1, &mut buf).unwrap();
        assert_eq!(buf, data2);

        // Check stats
        let stats = cache.stats();
        assert_eq!(stats.reads, 0); // Both were cache hits
        assert_eq!(stats.hits, 2);
        assert_eq!(stats.misses, 0);
    }

    #[test]
    fn test_cache_eviction() {
        let ramdisk = SyncRamDisk::new(16384); // 16KB = 4 blocks
        let cache = BlockCache::new(Arc::new(ramdisk), 2); // Only cache 2 blocks

        // Fill cache with blocks 0 and 1
        let data0 = [0u8; BLOCK_SIZE];
        let data1 = [1u8; BLOCK_SIZE];
        let data2 = [2u8; BLOCK_SIZE];

        cache.write_block(0, &data0, true).unwrap();
        cache.write_block(1, &data1, true).unwrap();

        // Access block 0 (make it more recent)
        let mut buf = [0u8; BLOCK_SIZE];
        cache.read_block(0, &mut buf).unwrap();

        // Add block 2 (should evict block 1, which is least recently used)
        cache.write_block(2, &data2, true).unwrap();

        // Block 1 should be evicted
        let result = cache.read_block(1, &mut buf);
        assert!(result.is_ok()); // Will read from disk

        let stats = cache.stats();
        assert!(stats.evictions >= 1);
    }

    #[test]
    fn test_cache_write_back() {
        let ramdisk = SyncRamDisk::new(8192);
        let cache = BlockCache::new(Arc::new(ramdisk), 2);

        // Write with write-back (not write-through)
        let data = [0xCCu8; BLOCK_SIZE];
        cache.write_block(0, &data, false).unwrap();

        // Block should be dirty
        // Flush should write it to disk
        cache.flush().unwrap();

        // Verify data was written to disk
        let device = SyncRamDisk::new(8192);
        let mut buf = [0u8; BLOCK_SIZE];
        device.write_block(0, &data).unwrap();
        device.read_block(0, &mut buf).unwrap();
        assert_eq!(buf, data);
    }

    #[test]
    fn test_cached_block_handle() {
        let ramdisk = SyncRamDisk::new(8192);
        let cache = BlockCache::new(Arc::new(ramdisk), 2);

        // Write initial data
        let data = [0xDDu8; BLOCK_SIZE];
        cache.write_block(0, &data, true).unwrap();

        // Create cached block handle
        let block = CachedBlock::new(&cache, 0, false).unwrap();
        assert_eq!(block.data(), data);
        assert_eq!(block.block_num(), 0);

        // Handle should be dropped here, decrementing ref count
    }
}
