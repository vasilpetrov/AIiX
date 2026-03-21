//! Block device abstraction for BTRFS
//!
//! Provides a trait-based interface for block storage devices,
//! with implementations for RAM disk and (optionally) file-backed storage.

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;

/// Error type for block device operations
#[derive(Debug, Clone)]
pub enum BlockDeviceError {
    /// I/O error (read/write failure)
    IoError(String),
    /// Invalid offset or size
    InvalidRange(String),
    /// Device is full
    OutOfSpace,
    /// Device not ready
    NotReady,
}

impl fmt::Display for BlockDeviceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BlockDeviceError::IoError(msg) => write!(f, "I/O error: {}", msg),
            BlockDeviceError::InvalidRange(msg) => write!(f, "Invalid range: {}", msg),
            BlockDeviceError::OutOfSpace => write!(f, "Device out of space"),
            BlockDeviceError::NotReady => write!(f, "Device not ready"),
        }
    }
}

/// Result type for block device operations
pub type Result<T> = core::result::Result<T, BlockDeviceError>;

/// Block device trait for abstract storage
pub trait BlockDevice: Send + Sync {
    /// Read data from the device at specified offset
    fn read(&self, offset: u64, buf: &mut [u8]) -> Result<()>;

    /// Write data to the device at specified offset
    fn write(&self, offset: u64, buf: &[u8]) -> Result<()>;

    /// Flush any pending writes to persistent storage
    fn sync(&self) -> Result<()>;

    /// Get total size of the device in bytes
    fn size(&self) -> u64;

    /// Get block size (minimum read/write unit)
    fn block_size(&self) -> usize {
        4096 // Default BTRFS block size
    }

    /// Check if device is ready for operations
    fn is_ready(&self) -> bool {
        true
    }

    /// Read a complete block at block index
    fn read_block(&self, block_index: u64, buf: &mut [u8]) -> Result<()> {
        let block_size = self.block_size() as u64;
        let offset = block_index * block_size;

        if buf.len() != block_size as usize {
            return Err(BlockDeviceError::InvalidRange(format!(
                "Buffer size {} doesn't match block size {}",
                buf.len(),
                block_size
            )));
        }

        self.read(offset, buf)
    }

    /// Write a complete block at block index
    fn write_block(&self, block_index: u64, buf: &[u8]) -> Result<()> {
        let block_size = self.block_size() as u64;
        let offset = block_index * block_size;

        if buf.len() != block_size as usize {
            return Err(BlockDeviceError::InvalidRange(format!(
                "Buffer size {} doesn't match block size {}",
                buf.len(),
                block_size
            )));
        }

        self.write(offset, buf)
    }
}

/// In-memory RAM disk implementation
pub struct RamDisk {
    /// Storage data
    data: Vec<u8>,
    /// Total size in bytes
    size: u64,
    /// Whether the device is read-only
    read_only: bool,
}

impl RamDisk {
    /// Create a new RAM disk with specified size
    pub fn new(size_bytes: u64) -> Self {
        let mut data = Vec::new();
        data.resize(size_bytes as usize, 0);

        Self {
            data,
            size: size_bytes,
            read_only: false,
        }
    }

    /// Create a read-only RAM disk from existing data
    pub fn from_data(data: Vec<u8>) -> Self {
        let size = data.len() as u64;

        Self {
            data,
            size,
            read_only: true,
        }
    }

    /// Get reference to underlying data (for testing)
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Get mutable reference to underlying data (for testing)
    pub fn data_mut(&mut self) -> &mut [u8] {
        &mut self.data
    }

    /// Make the RAM disk read-only
    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }
}

impl BlockDevice for RamDisk {
    fn read(&self, offset: u64, buf: &mut [u8]) -> Result<()> {
        let end_offset = offset + buf.len() as u64;

        if end_offset > self.size {
            return Err(BlockDeviceError::InvalidRange(format!(
                "Read range {}..{} exceeds device size {}",
                offset, end_offset, self.size
            )));
        }

        let start = offset as usize;
        let end = end_offset as usize;

        buf.copy_from_slice(&self.data[start..end]);
        Ok(())
    }

    fn write(&self, offset: u64, buf: &[u8]) -> Result<()> {
        if self.read_only {
            return Err(BlockDeviceError::IoError("Device is read-only".to_string()));
        }

        let end_offset = offset + buf.len() as u64;

        if end_offset > self.size {
            return Err(BlockDeviceError::InvalidRange(format!(
                "Write range {}..{} exceeds device size {}",
                offset, end_offset, self.size
            )));
        }

        // We need mutable access, so we'll use interior mutability
        // In a real implementation, we'd use a Mutex or similar
        // For now, we'll panic if called on a shared reference
        // This is acceptable for our initial implementation
        panic!("RamDisk::write called on immutable reference - use mutable reference or interior mutability");
    }

    fn sync(&self) -> Result<()> {
        // RAM disk is always in sync
        Ok(())
    }

    fn size(&self) -> u64 {
        self.size
    }

    fn is_ready(&self) -> bool {
        !self.data.is_empty()
    }
}

// Provide interior mutability for RamDisk
use spin::Mutex;

/// Thread-safe RAM disk with interior mutability
pub struct SyncRamDisk {
    inner: Mutex<RamDisk>,
}

impl SyncRamDisk {
    /// Create a new synchronized RAM disk
    pub fn new(size_bytes: u64) -> Self {
        Self {
            inner: Mutex::new(RamDisk::new(size_bytes)),
        }
    }

    /// Create from existing data
    pub fn from_data(data: Vec<u8>) -> Self {
        Self {
            inner: Mutex::new(RamDisk::from_data(data)),
        }
    }
}

impl BlockDevice for SyncRamDisk {
    fn read(&self, offset: u64, buf: &mut [u8]) -> Result<()> {
        let disk = self.inner.lock();
        disk.read(offset, buf)
    }

    fn write(&self, offset: u64, buf: &[u8]) -> Result<()> {
        let mut disk = self.inner.lock();

        let end_offset = offset + buf.len() as u64;

        if end_offset > disk.size {
            return Err(BlockDeviceError::InvalidRange(format!(
                "Write range {}..{} exceeds device size {}",
                offset, end_offset, disk.size
            )));
        }

        if disk.read_only {
            return Err(BlockDeviceError::IoError("Device is read-only".to_string()));
        }

        let start = offset as usize;
        let end = end_offset as usize;

        disk.data[start..end].copy_from_slice(buf);
        Ok(())
    }

    fn sync(&self) -> Result<()> {
        Ok(())
    }

    fn size(&self) -> u64 {
        let disk = self.inner.lock();
        disk.size
    }

    fn is_ready(&self) -> bool {
        let disk = self.inner.lock();
        disk.is_ready()
    }
}

/// Null block device for testing (always fails)
pub struct NullBlockDevice {
    size: u64,
}

impl NullBlockDevice {
    pub fn new(size: u64) -> Self {
        Self { size }
    }
}

impl BlockDevice for NullBlockDevice {
    fn read(&self, _offset: u64, _buf: &mut [u8]) -> Result<()> {
        Err(BlockDeviceError::IoError("Null device".to_string()))
    }

    fn write(&self, _offset: u64, _buf: &[u8]) -> Result<()> {
        Err(BlockDeviceError::IoError("Null device".to_string()))
    }

    fn sync(&self) -> Result<()> {
        Err(BlockDeviceError::IoError("Null device".to_string()))
    }

    fn size(&self) -> u64 {
        self.size
    }

    fn is_ready(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ramdisk_basic() {
        let mut ramdisk = RamDisk::new(1024);

        // Test write (requires mutable reference)
        let test_data = [0xAA, 0xBB, 0xCC, 0xDD];
        ramdisk.data_mut()[0..4].copy_from_slice(&test_data);

        // Test read
        let mut buf = [0u8; 4];
        let ramdisk_ref = &ramdisk;
        ramdisk_ref.read(0, &mut buf).unwrap();
        assert_eq!(buf, test_data);
    }

    #[test]
    fn test_sync_ramdisk() {
        let ramdisk = SyncRamDisk::new(1024);

        // Test write
        let test_data = [0x11, 0x22, 0x33, 0x44];
        ramdisk.write(0, &test_data).unwrap();

        // Test read
        let mut buf = [0u8; 4];
        ramdisk.read(0, &mut buf).unwrap();
        assert_eq!(buf, test_data);

        // Test size
        assert_eq!(ramdisk.size(), 1024);
    }

    #[test]
    fn test_block_operations() {
        let ramdisk = SyncRamDisk::new(8192); // 8KB

        // Test block write/read
        let block_data = [0xFFu8; 4096];
        ramdisk.write_block(0, &block_data).unwrap();

        let mut read_buf = [0u8; 4096];
        ramdisk.read_block(0, &mut read_buf).unwrap();
        assert_eq!(read_buf, block_data);

        // Test second block
        let block2_data = [0xAAu8; 4096];
        ramdisk.write_block(1, &block2_data).unwrap();

        let mut read_buf2 = [0u8; 4096];
        ramdisk.read_block(1, &mut read_buf2).unwrap();
        assert_eq!(read_buf2, block2_data);
    }

    #[test]
    fn test_error_handling() {
        let ramdisk = SyncRamDisk::new(1024);

        // Test out of bounds read
        let mut buf = [0u8; 1025];
        let result = ramdisk.read(0, &mut buf);
        assert!(matches!(result, Err(BlockDeviceError::InvalidRange(_))));

        // Test out of bounds write
        let data = [0u8; 1025];
        let result = ramdisk.write(0, &data);
        assert!(matches!(result, Err(BlockDeviceError::InvalidRange(_))));
    }
}
