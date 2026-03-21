//! BTRFS on-disk data structures
//!
//! This module contains the exact byte-for-byte representations of
//! BTRFS on-disk structures, using #[repr(C, packed)] to ensure
//! proper alignment and layout.

use core::mem::size_of;

/// BTRFS block size (4KB)
pub const BTRFS_BLOCK_SIZE: usize = 4096;

/// BTRFS superblock magic value
pub const BTRFS_SUPER_MAGIC: [u8; 8] = *b"_BHRfS_M";

/// BTRFS header structure (present at start of every block)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsHeader {
    /// Checksum of the rest of the block (CRC32C)
    pub csum: [u8; 32],
    /// Filesystem UUID
    pub fsid: [u8; 16],
    /// Logical address of this block
    pub bytenr: u64,
    /// Block flags
    pub flags: u64,
    /// Chunk tree UUID
    pub chunk_tree_uid: [u8; 16],
    /// Transaction ID (generation)
    pub generation: u64,
    /// Tree ID that owns this block
    pub owner: u64,
    /// Number of items in this node
    pub nritems: u32,
    /// Level in B-tree (0 = leaf)
    pub level: u8,
    // Note: There are 7 bytes of padding here in the actual structure
    // to make the header 101 bytes total
}

impl BtrfsHeader {
    /// Size of BtrfsHeader in bytes
    pub const SIZE: usize = size_of::<Self>();
    
    /// Create a new header with default values
    pub fn new() -> Self {
        Self {
            csum: [0; 32],
            fsid: [0; 16],
            bytenr: 0,
            flags: 0,
            chunk_tree_uid: [0; 16],
            generation: 0,
            owner: 0,
            nritems: 0,
            level: 0,
        }
    }
    
    /// Check if this is a leaf node (level == 0)
    pub fn is_leaf(&self) -> bool {
        self.level == 0
    }
    
    /// Check if this is an internal node (level > 0)
    pub fn is_internal(&self) -> bool {
        self.level > 0
    }
    
    /// Calculate checksum for block data (excluding csum field)
    pub fn calculate_checksum(&self, block_data: &[u8]) -> [u8; 32] {
        // Skip the first 32 bytes (csum field)
        let data_to_hash = if block_data.len() > 32 {
            &block_data[32..]
        } else {
            &[]
        };
        
        let crc = crc32c::calculate(data_to_hash);
        
        // Convert u32 to [u8; 32] (BTRFS uses 32-byte checksums)
        let mut result = [0u8; 32];
        result[0..4].copy_from_slice(&crc.to_le_bytes());
        result
    }
    
    /// Verify checksum for block data
    pub fn verify_checksum(&self, block_data: &[u8]) -> bool {
        let calculated = self.calculate_checksum(block_data);
        calculated == self.csum
    }
    
    /// Update checksum in header
    pub fn update_checksum(&mut self, block_data: &[u8]) {
        self.csum = self.calculate_checksum(block_data);
    }
}

/// BTRFS disk key (used in B-trees)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BtrfsDiskKey {
    /// Object ID (varies by tree type)
    pub objectid: u64,
    /// Item type
    pub type_: u8,
    /// Offset (meaning depends on item type)
    pub offset: u64,
}

impl BtrfsDiskKey {
    /// Size of BtrfsDiskKey in bytes
    pub const SIZE: usize = size_of::<Self>();
}

/// BTRFS item (in leaf nodes)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsItem {
    /// Key for this item
    pub key: BtrfsDiskKey,
    /// Offset of data within leaf block
    pub offset: u32,
    /// Size of data
    pub size: u32,
}

impl BtrfsItem {
    /// Size of BtrfsItem in bytes
    pub const SIZE: usize = size_of::<Self>();
}

/// BTRFS superblock (4096 bytes total)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsSuperblock {
    // 0x00 - 0x3F: Checksum information
    /// Checksum of everything after this field (CRC32C)
    pub csum: [u8; 32],
    /// Filesystem UUID
    pub fsid: [u8; 16],
    /// Logical address of this block
    pub bytenr: u64,
    
    // 0x40 - 0x7F: Basic filesystem info
    /// Flags
    pub flags: u64,
    /// Magic value ("_BHRfS_M")
    pub magic: [u8; 8],
    /// Generation
    pub generation: u64,
    /// Root of root tree
    pub root: u64,
    /// Root of chunk tree
    pub chunk_root: u64,
    /// Root of log tree
    pub log_root: u64,
    
    // 0x80 - 0xBF: Log information
    /// Log root transid
    pub log_root_transid: u64,
    /// Total bytes
    pub total_bytes: u64,
    /// Bytes used
    pub bytes_used: u64,
    /// Root for extent allocation tree
    pub root_dir_objectid: u64,
    /// Number of devices
    pub num_devices: u64,
    
    // 0xC0 - 0xFF: Filesystem limits
    /// Sector size
    pub sectorsize: u32,
    /// Node (block) size
    pub nodesize: u32,
    /// Leaf size
    pub leafsize: u32,
    /// Stripesize
    pub stripesize: u32,
    /// System chunk array size
    pub sys_chunk_array_size: u32,
    
    // 0x100 - 0x8FF: System chunk array (bootstrap for chunk tree)
    /// System chunk array (max 2048 bytes)
    pub sys_chunk_array: [u8; 2048],
    
    // 0x900 - 0xFFF: Root backups and other metadata
    /// Root backup slots (4 slots)
    pub root_backups: [BtrfsRootBackup; 4],
    // Remaining space is padding/reserved
    pub _reserved: [u8; 565],
}

impl BtrfsSuperblock {
    /// Size of BtrfsSuperblock in bytes
    pub const SIZE: usize = size_of::<Self>();
    
    /// Check if magic value is correct
    pub fn check_magic(&self) -> bool {
        self.magic == BTRFS_SUPER_MAGIC
    }
    
    /// Get block size (nodesize)
    pub fn block_size(&self) -> usize {
        self.nodesize as usize
    }
}

/// BTRFS root backup (for recovery)
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsRootBackup {
    /// Tree ID
    pub tree_root: u64,
    /// Generation
    pub tree_root_gen: u64,
    /// Chunk root
    pub chunk_root: u64,
    /// Chunk root generation
    pub chunk_root_gen: u64,
    /// Extent root
    pub extent_root: u64,
    /// Extent root generation
    pub extent_root_gen: u64,
    /// FS tree root
    pub fs_root: u64,
    /// FS tree root generation
    pub fs_root_gen: u64,
    /// Dev root
    pub dev_root: u64,
    /// Dev root generation
    pub dev_root_gen: u64,
    /// Csum root
    pub csum_root: u64,
    /// Csum root generation
    pub csum_root_gen: u64,
    /// Total bytes
    pub total_bytes: u64,
    /// Bytes used
    pub bytes_used: u64,
    /// Number of devices
    pub num_devices: u64,
    // Padding
    pub _reserved: [u64; 8],
}

/// BTRFS item types
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtrfsItemType {
    /// Inode item
    InodeItem = 1,
    /// Directory item
    DirItem = 2,
    /// Directory index
    DirIndex = 3,
    /// Extent data
    ExtentData = 4,
    /// Extent reference
    ExtentRef = 5,
    /// Block group item
    BlockGroupItem = 6,
    /// Dev item
    DevItem = 7,
    /// Chunk item
    ChunkItem = 8,
    /// Root item
    RootItem = 9,
    /// Extent item
    ExtentItem = 10,
    /// Metadata item
    MetadataItem = 11,
    /// Tree block ref
    TreeBlockRef = 12,
    /// Extent data ref
    ExtentDataRef = 13,
    /// Csum item
    CsumItem = 14,
    /// Qgroup status
    QgroupStatus = 15,
    /// Qgroup info
    QgroupInfo = 16,
    /// Dev extents
    DevExtents = 17,
    /// Unknown/unsupported type
    Unknown = 255,
}

impl From<u8> for BtrfsItemType {
    fn from(value: u8) -> Self {
        match value {
            1 => BtrfsItemType::InodeItem,
            2 => BtrfsItemType::DirItem,
            3 => BtrfsItemType::DirIndex,
            4 => BtrfsItemType::ExtentData,
            5 => BtrfsItemType::ExtentRef,
            6 => BtrfsItemType::BlockGroupItem,
            7 => BtrfsItemType::DevItem,
            8 => BtrfsItemType::ChunkItem,
            9 => BtrfsItemType::RootItem,
            10 => BtrfsItemType::ExtentItem,
            11 => BtrfsItemType::MetadataItem,
            12 => BtrfsItemType::TreeBlockRef,
            13 => BtrfsItemType::ExtentDataRef,
            14 => BtrfsItemType::CsumItem,
            15 => BtrfsItemType::QgroupStatus,
            16 => BtrfsItemType::QgroupInfo,
            17 => BtrfsItemType::DevExtents,
            _ => BtrfsItemType::Unknown,
        }
    }
}

/// BTRFS tree IDs
#[repr(u64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtrfsTreeId {
    /// Root tree (contains pointers to other trees)
    Root = 1,
    /// Extent tree (block allocation)
    Extent = 2,
    /// Chunk tree (logical→physical mapping)
    Chunk = 3,
    /// Device tree
    Dev = 4,
    /// Filesystem tree (actual file data)
    FsTree = 5,
    /// Root tree (alternate)
    RootTree = 6,
    /// Checksum tree
    Csum = 7,
    /// Quota tree
    Quota = 8,
    /// UUID tree
    Uuid = 9,
    /// Free space tree
    FreeSpace = 10,
}

/// BTRFS inode item
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsInodeItem {
    /// Generation
    pub generation: u64,
    /// Transaction ID that created this inode
    pub transid: u64,
    /// Size in bytes
    pub size: u64,
    /// Number of bytes used
    pub nbytes: u64,
    /// Block group
    pub block_group: u64,
    /// Link count
    pub nlink: u32,
    /// User ID
    pub uid: u32,
    /// Group ID
    pub gid: u32,
    /// Mode/permissions
    pub mode: u32,
    /// Read-only flag
    pub rdev: u64,
    /// Flags
    pub flags: u64,
    /// Sequence number
    pub sequence: u64,
    /// Reserved
    pub reserved: [u64; 4],
    /// Access time (seconds)
    pub atime: u64,
    /// Access time (nanoseconds)
    pub atime_nsec: u32,
    /// Change time (seconds)
    pub ctime: u64,
    /// Change time (nanoseconds)
    pub ctime_nsec: u32,
    /// Modification time (seconds)
    pub mtime: u64,
    /// Modification time (nanoseconds)
    pub mtime_nsec: u32,
    /// Creation time (seconds)
    pub otime: u64,
    /// Creation time (nanoseconds)
    pub otime_nsec: u32,
}

/// BTRFS directory item
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsDirItem {
    /// Location of child inode
    pub location: BtrfsDiskKey,
    /// Transaction ID
    pub transid: u64,
    /// Data length
    pub data_len: u16,
    /// Name length
    pub name_len: u16,
    /// Type (file, directory, etc.)
    pub type_: u8,
    // Name and data follow in the item data
}

/// BTRFS extent data item
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsFileExtentItem {
    /// Generation
    pub generation: u64,
    /// Logical disk byte number (starting byte of extent)
    pub disk_bytenr: u64,
    /// Logical byte number within extent
    pub disk_num_bytes: u64,
    /// Offset within the extent
    pub offset: u64,
    /// Logical number of bytes in file
    pub num_bytes: u64,
    /// Compression type (0 = none, 1 = zlib, 2 = lzo, 3 = zstd)
    pub compression: u8,
    /// Encryption type
    pub encryption: u8,
    /// Other encoding
    pub other_encoding: u16,
    /// Type (0 = inline, 1 = regular, 2 = prealloc)
    pub type_: u8,
}

/// BTRFS chunk item
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsChunkItem {
    /// Size of this chunk
    pub length: u64,
    /// Object ID of root referencing this chunk
    pub owner: u64,
    /// Stripe length
    pub stripe_len: u64,
    /// Type (flags)
    pub type_: u64,
    /// Optimal IO alignment
    pub io_align: u32,
    /// Optimal IO width
    pub io_width: u32,
    /// Minimal IO size
    pub sector_size: u32,
    /// Number of stripes
    pub num_stripes: u16,
    /// Sub-stripes
    pub sub_stripes: u16,
    // Stripe information follows
}

/// BTRFS stripe
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsStripe {
    /// Device ID
    pub devid: u64,
    /// Offset on device
    pub offset: u64,
    /// Device UUID
    pub dev_uuid: [u8; 16],
}

/// BTRFS dev item
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsDevItem {
    /// Device ID
    pub devid: u64,
    /// Number of bytes
    pub total_bytes: u64,
    /// Number of bytes used
    pub bytes_used: u64,
    /// Optimal IO alignment
    pub io_align: u32,
    /// Optimal IO width
    pub io_width: u32,
    /// Minimal IO size
    pub sector_size: u32,
    /// Device type
    pub type_: u64,
    /// Generation
    pub generation: u64,
    /// Start offset
    pub start_offset: u64,
    /// Device group
    pub dev_group: u32,
    /// Seek speed
    pub seek_speed: u8,
    /// Bandwidth
    pub bandwidth: u8,
    /// Device UUID
    pub uuid: [u8; 16],
    /// FS UUID
    pub fsid: [u8; 16],
}

/// BTRFS root item
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsRootItem {
    /// Inode item
    pub inode: BtrfsInodeItem,
    /// Generation
    pub generation: u64,
    /// Root directory ID
    pub root_dirid: u64,
    /// Byte number of root node
    pub bytenr: u64,
    /// Byte limit
    pub byte_limit: u64,
    /// Bytes used
    pub bytes_used: u64,
    /// Last snapshot generation
    pub last_snapshot: u64,
    /// Flags
    pub flags: u64,
    /// References
    pub refs: u32,
    /// Drop progress
    pub drop_progress: BtrfsDiskKey,
    /// Drop level
    pub drop_level: u8,
    /// Level
    pub level: u8,
    /// Generation v2
    pub generation_v2: u64,
    /// UUID
    pub uuid: [u8; 16],
    /// Parent UUID
    pub parent_uuid: [u8; 16],
    /// Received UUID
    pub received_uuid: [u8; 16],
    /// Generation v3
    pub ctransid: u64,
    /// Otransid
    pub otransid: u64,
    /// Stransid
    pub stransid: u64,
    /// Rtransid
    pub rtransid: u64,
    /// Ctime
    pub ctime: u64,
    /// Otime
    pub otime: u64,
    /// Stime
    pub stime: u64,
    /// Rtime
    pub rtime: u64,
    /// Reserved
    pub reserved: [u64; 8],
}

/// BTRFS extent item
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsExtentItem {
    /// Reference count
    pub refs: u64,
    /// Generation
    pub generation: u64,
    /// Flags
    pub flags: u64,
}

/// BTRFS checksum item
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct BtrfsCsumItem {
    /// Checksum data (variable length, typically 4 bytes per checksum)
    // Note: This is a variable-length structure
}

/// CRC32C (Castagnoli) implementation for BTRFS
pub mod crc32c {
    /// CRC32C polynomial: 0x1EDC6F41 (reversed: 0x82F63B78)
    const CRC32C_POLY: u32 = 0x82F63B78;
    
    /// Precomputed CRC32C table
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
    
    /// Calculate CRC32C checksum for data
    pub fn calculate(data: &[u8]) -> u32 {
        let mut crc = 0xFFFFFFFFu32;
        
        for &byte in data {
            let index = ((crc ^ byte as u32) & 0xFF) as usize;
            crc = (crc >> 8) ^ CRC32C_TABLE[index];
        }
        
        crc ^ 0xFFFFFFFF
    }
    
    /// Verify CRC32C checksum
    pub fn verify(data: &[u8], expected: u32) -> bool {
        calculate(data) == expected
    }
    
    #[cfg(test)]
    mod tests {
        use super::*;
        
        #[test]
        fn test_crc32c_empty() {
            assert_eq!(calculate(b""), 0);
        }
        
        #[test]
        fn test_crc32c_simple() {
            // Test vector from RFC 3720
            assert_eq!(calculate(b"123456789"), 0xE3069283);
        }
        
        #[test]
        fn test_crc32c_verify() {
            let data = b"test data";
            let crc = calculate(data);
            assert!(verify(data, crc));
            assert!(!verify(data, crc ^ 0xFFFFFFFF));
        }
    }
}

/// Helper functions for working with BTRFS structures
pub mod helpers {
    use super::*;
    
    /// Calculate offset of item data within a leaf block
    pub fn item_data_offset(header: &BtrfsHeader, item: &BtrfsItem) -> usize {
        // Data starts after all items
        let items_end = BtrfsHeader::SIZE + (header.nritems as usize * BtrfsItem::SIZE);
        items_end + item.offset as usize
    }
    
    /// Get slice of item data from a leaf block
    pub fn get_item_data<'a>(block: &'a [u8], header: &BtrfsHeader, item: &BtrfsItem) -> Option<&'a [u8]> {
        let offset = item_data_offset(header, item);
        let end = offset + item.size as usize;
        
        if end <= block.len() {
            Some(&block[offset..end])
        } else {
            None
        }
    }
    
    /// Parse a BtrfsDiskKey from bytes
    pub fn parse_disk_key(bytes: &[u8]) -> Option<BtrfsDiskKey> {
        if bytes.len() < BtrfsDiskKey::SIZE {
            return None;
        }
        
        // Safe because we know the size and alignment
        let key = unsafe {
            core::ptr::read_unaligned(bytes.as_ptr() as *const BtrfsDiskKey)
        };
        
        Some(key)
    }
    
    /// Parse a BtrfsItem from bytes
    pub fn parse_item(bytes: &[u8]) -> Option<BtrfsItem> {
        if bytes.len() < BtrfsItem::SIZE {
            return None;
        }
        
        // Safe because we know the size and alignment
        let item = unsafe {
            core::ptr::read_unaligned(bytes.as_ptr() as *const BtrfsItem)
        };
        
        Some(item)
    }
    
    /// Parse a BtrfsHeader from bytes
    pub fn parse_header(bytes: &[u8]) -> Option<BtrfsHeader> {
        if bytes.len() < BtrfsHeader::SIZE {
            return None;
        }
        
        // Safe because we know the size and alignment
        let header = unsafe {
            core::ptr::read_unaligned(bytes.as_ptr() as *const BtrfsHeader)
        };
        
        Some(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sizes() {
        // Verify structure sizes match expectations
        assert_eq!(size_of::<BtrfsHeader>(), 101);
        assert_eq!(size_of::<BtrfsDiskKey>(), 17);
        assert_eq!(size_of::<BtrfsItem>(), 25);
        assert_eq!(size_of::<BtrfsSuperblock>(), 4096);
    }
    
    #[test]
    fn test_magic() {
        assert_eq!(BTRFS_SUPER_MAGIC, *b"_BHRfS_M");
    }
    
    #[test]
    fn test_item_type_conversion() {
        assert_eq!(BtrfsItemType::from(1), BtrfsItemType::InodeItem);
        assert_eq!(BtrfsItemType::from(4), BtrfsItemType::ExtentData);
        assert_eq!(BtrfsItemType::from(255), BtrfsItemType::Unknown);
    }
}