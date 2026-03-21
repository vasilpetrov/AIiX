//! BTRFS tree management
//!
//! This module manages the different B-tree types in BTRFS:
//! - Root tree (tree of trees)
//! - Extent tree (block allocation)
//! - Chunk tree (logical→physical mapping)
//! - Filesystem tree (file data and metadata)
//! - Checksum tree (data integrity)

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::block_device::Result as BlockResult;
use super::btree::{BTreeError, BTreeManager};
use super::cache::BlockCache;
use super::structures::{
    BtrfsDirItem, BtrfsDiskKey, BtrfsExtentData, BtrfsInodeItem, BtrfsItemType, BtrfsRootItem,
    BtrfsTreeId,
};

/// Directory entry information
#[derive(Debug, Clone)]
pub struct DirectoryEntry {
    /// Entry name
    pub name: String,
    /// Inode number
    pub inode: u64,
    /// Item type (file, directory, etc.)
    pub item_type: u8,
    /// Inode information (if available)
    pub inode_info: Option<BtrfsInodeItem>,
}

/// Tree manager for all BTRFS trees
pub struct TreeManager {
    /// Block cache
    cache: BlockCache,
    /// Root tree manager
    root_tree: Option<BTreeManager>,
    /// Extent tree manager
    extent_tree: Option<BTreeManager>,
    /// Chunk tree manager
    chunk_tree: Option<BTreeManager>,
    /// Filesystem tree manager
    fs_tree: Option<BTreeManager>,
    /// Checksum tree manager
    csum_tree: Option<BTreeManager>,
    /// Map of tree ID to root block
    tree_roots: BTreeMap<u64, u64>,
}

impl TreeManager {
    /// Create a new tree manager
    pub fn new() -> Self {
        Self {
            cache: BlockCache::new(
                alloc::sync::Arc::new(super::block_device::RamDisk::new(64 * 1024 * 1024)),
                1024,
            ),
            root_tree: None,
            extent_tree: None,
            chunk_tree: None,
            fs_tree: None,
            csum_tree: None,
            tree_roots: BTreeMap::new(),
        }
    }

    /// Initialize trees from superblock
    pub fn initialize_trees(&mut self, root_block: u64) -> BlockResult<()> {
        // Create root tree
        self.root_tree = Some(BTreeManager::new(
            self.cache.clone(),
            root_block,
            BtrfsTreeId::Root as u64,
        ));

        // Initialize tree roots from root tree
        self.load_tree_roots()?;

        // Create other trees
        if let Some(fs_root) = self.tree_roots.get(&(BtrfsTreeId::FsTree as u64)) {
            self.fs_tree = Some(BTreeManager::new(
                self.cache.clone(),
                *fs_root,
                BtrfsTreeId::FsTree as u64,
            ));
        }

        if let Some(extent_root) = self.tree_roots.get(&(BtrfsTreeId::Extent as u64)) {
            self.extent_tree = Some(BTreeManager::new(
                self.cache.clone(),
                *extent_root,
                BtrfsTreeId::Extent as u64,
            ));
        }

        if let Some(chunk_root) = self.tree_roots.get(&(BtrfsTreeId::Chunk as u64)) {
            self.chunk_tree = Some(BTreeManager::new(
                self.cache.clone(),
                *chunk_root,
                BtrfsTreeId::Chunk as u64,
            ));
        }

        Ok(())
    }

    /// Load tree roots from root tree
    fn load_tree_roots(&mut self) -> Result<(), BTreeError> {
        let root_tree = self
            .root_tree
            .as_ref()
            .ok_or_else(|| BTreeError::IoError("Root tree not initialized".to_string()))?;

        // Search for root items in root tree
        // Root items have key.objectid = tree_id, key.type = BtrfsItemType::RootItem
        for tree_id in 1..=10 {
            let key = BtrfsDiskKey {
                objectid: tree_id,
                type_: BtrfsItemType::RootItem as u8,
                offset: 0,
            };

            if let Some(data) = root_tree.get(&key)? {
                // Parse root item
                if data.len() >= core::mem::size_of::<BtrfsRootItem>() {
                    let root_item =
                        unsafe { core::ptr::read_unaligned(data.as_ptr() as *const BtrfsRootItem) };
                    self.tree_roots.insert(tree_id, root_item.bytenr);
                }
            }
        }

        Ok(())
    }

    /// Get filesystem tree manager
    pub fn fs_tree(&self) -> Result<&BTreeManager, String> {
        self.fs_tree
            .as_ref()
            .ok_or_else(|| "Filesystem tree not initialized".to_string())
    }

    /// Get filesystem tree manager (mutable)
    pub fn fs_tree_mut(&mut self) -> Result<&mut BTreeManager, String> {
        self.fs_tree
            .as_mut()
            .ok_or_else(|| "Filesystem tree not initialized".to_string())
    }

    /// Create a new inode
    pub fn create_inode(
        &mut self,
        inode_num: u64,
        mode: u32,
        uid: u32,
        gid: u32,
    ) -> Result<(), String> {
        let fs_tree = self.fs_tree_mut()?;

        let inode_item = BtrfsInodeItem {
            generation: 1,
            transid: 1,
            size: 0,
            nbytes: 0,
            block_group: 0,
            nlink: 1,
            uid,
            gid,
            mode,
            rdev: 0,
            flags: 0,
            sequence: 0,
            reserved: [0; 4],
            atime: 0,
            ctime: 0,
            mtime: 0,
            otime: 0,
        };

        let key = BtrfsDiskKey {
            objectid: inode_num,
            type_: BtrfsItemType::InodeItem as u8,
            offset: 0,
        };

        let data = unsafe {
            core::slice::from_raw_parts(
                &inode_item as *const _ as *const u8,
                core::mem::size_of::<BtrfsInodeItem>(),
            )
        };

        fs_tree
            .insert(key, data)
            .map_err(|e| format!("Failed to create inode: {:?}", e))
    }

    /// Create a directory entry
    pub fn create_dir_entry(
        &mut self,
        parent_inode: u64,
        name: &str,
        child_inode: u64,
        child_type: u8,
    ) -> Result<(), String> {
        let fs_tree = self.fs_tree_mut()?;

        // Create dir item
        let mut dir_item = BtrfsDirItem {
            location: BtrfsDiskKey {
                objectid: child_inode,
                type_: child_type,
                offset: 0,
            },
            transid: 1,
            data_len: 0,
            name_len: name.len() as u16,
            type_: child_type,
        };

        // Create data buffer with dir item followed by name
        let mut data = Vec::with_capacity(core::mem::size_of::<BtrfsDirItem>() + name.len());
        let dir_item_bytes = unsafe {
            core::slice::from_raw_parts(
                &dir_item as *const _ as *const u8,
                core::mem::size_of::<BtrfsDirItem>(),
            )
        };
        data.extend_from_slice(dir_item_bytes);
        data.extend_from_slice(name.as_bytes());

        let key = BtrfsDiskKey {
            objectid: parent_inode,
            type_: BtrfsItemType::DirItem as u8,
            offset: 0, // TODO: Proper hash-based offset
        };

        fs_tree
            .insert(key, &data)
            .map_err(|e| format!("Failed to create dir entry: {:?}", e))
    }

    /// Look up a directory entry
    pub fn lookup_dir_entry(&self, parent_inode: u64, name: &str) -> Result<Option<u64>, String> {
        let fs_tree = self.fs_tree()?;
        
        // Search for dir items in parent directory
        let start_key = BtrfsDiskKey {
            objectid: parent_inode,
            type_: BtrfsItemType::DirItem as u8,
            offset: 0,
        };

        let end_key = BtrfsDiskKey {
            objectid: parent_inode,
            type_: BtrfsItemType::DirItem as u8,
            offset: u64::MAX,
        };

        let entries = fs_tree.range_query(Some(&start_key), Some(&end_key))
            .map_err(|e| format!("Failed to query directory: {:?}", e))?;

        for (_, entry_data) in entries {
            if entry_data.len() >= core::mem::size_of::<BtrfsDirItem>() {
                let dir_item = unsafe {
                    core::ptr::read_unaligned(entry_data.as_ptr() as *const BtrfsDirItem)
                };
                
                // Extract name from data
                let name_start = core::mem::size_of::<BtrfsDirItem>();
                if name_start + dir_item.name_len as usize <= entry_data.len() {
                    let entry_name_bytes = &entry_data[name_start..name_start + dir_item.name_len as usize];
                    let entry_name = core::str::from_utf8(entry_name_bytes).unwrap_or("");
                    
                    if entry_name == name {
                        return Ok(Some(dir_item.location.objectid));
                    }
                }
            }
        }

        Ok(None)
    }

    /// List directory contents
    pub fn list_directory(&self, parent_inode: u64) -> Result<Vec<DirectoryEntry>, String> {
        let fs_tree = self.fs_tree()?;
        
        // Search for dir items in parent directory
        let start_key = BtrfsDiskKey {
            objectid: parent_inode,
            type_: BtrfsItemType::DirItem as u8,
            offset: 0,
        };

        let end_key = BtrfsDiskKey {
            objectid: parent_inode,
            type_: BtrfsItemType::DirItem as u8,
            offset: u64::MAX,
        };

        let entries = fs_tree.range_query(Some(&start_key), Some(&end_key))
            .map_err(|e| format!("Failed to query directory: {:?}", e))?;

        let mut result = Vec::new();
        
        for (_, entry_data) in entries {
            if entry_data.len() >= core::mem::size_of::<BtrfsDirItem>() {
                let dir_item = unsafe {
                    core::ptr::read_unaligned(entry_data.as_ptr() as *const BtrfsDirItem)
                };
                
                // Extract name from data
                let name_start = core::mem::size_of::<BtrfsDirItem>();
                if name_start + dir_item.name_len as usize <= entry_data.len() {
                    let entry_name_bytes = &entry_data[name_start..name_start + dir_item.name_len as usize];
                    let entry_name = core::str::from_utf8(entry_name_bytes)
                        .unwrap_or("")
                        .to_string();
                    
                    // Get inode information
                    let inode_key = BtrfsDiskKey {
                        objectid: dir_item.location.objectid,
                        type_: BtrfsItemType::InodeItem as u8,
                        offset: 0,
                    };
                    
                    let inode_info = if let Ok(Some(inode_data)) = fs_tree.get(&inode_key) {
                        if inode_data.len() >= core::mem::size_of::<BtrfsInodeItem>() {
                            Some(unsafe {
                                core::ptr::read_unaligned(inode_data.as_ptr() as *const BtrfsInodeItem)
                            })
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    
                    result.push(DirectoryEntry {
                        name: entry_name,
                        inode: dir_item.location.objectid,
                        item_type: dir_item.type_,
                        inode_info,
                    });
                }
            }
        }

        Ok(result)
    }
                }
            }
        }

        Ok(None)
    }

    /// Create extent data for a file
    pub fn create_extent_data(
        &mut self,
        inode_num: u64,
        offset: u64,
        data: &[u8],
    ) -> Result<(), String> {
        let fs_tree = self.fs_tree_mut()?;

        let extent_data = BtrfsExtentData {
            generation: 1,
            ram_bytes: data.len() as u64,
            compression: 0,
            encryption: 0,
            other_encoding: 0,
            type_: 1, // Regular file
        };

        let mut full_data =
            Vec::with_capacity(core::mem::size_of::<BtrfsExtentData>() + data.len());
        let extent_bytes = unsafe {
            core::slice::from_raw_parts(
                &extent_data as *const _ as *const u8,
                core::mem::size_of::<BtrfsExtentData>(),
            )
        };
        full_data.extend_from_slice(extent_bytes);
        full_data.extend_from_slice(data);

        let key = BtrfsDiskKey {
            objectid: inode_num,
            type_: BtrfsItemType::ExtentData as u8,
            offset,
        };

        fs_tree
            .insert(key, &full_data)
            .map_err(|e| format!("Failed to create extent data: {:?}", e))
    }

    /// Read extent data from a file
    pub fn read_extent_data(&self, inode_num: u64, offset: u64) -> Result<Option<Vec<u8>>, String> {
        let fs_tree = self.fs_tree()?;

        let key = BtrfsDiskKey {
            objectid: inode_num,
            type_: BtrfsItemType::ExtentData as u8,
            offset,
        };

        match fs_tree.get(&key) {
            Ok(Some(data)) => {
                if data.len() > core::mem::size_of::<BtrfsExtentData>() {
                    // Skip extent data header
                    Ok(Some(
                        data[core::mem::size_of::<BtrfsExtentData>()..].to_vec(),
                    ))
                } else {
                    Ok(None)
                }
            }
            Ok(None) => Ok(None),
            Err(e) => Err(format!("Failed to read extent data: {:?}", e)),
        }
    }

    /// Allocate a new block from extent tree
    pub fn allocate_block(&mut self, size: usize) -> Result<u64, String> {
        // TODO: Implement proper block allocation using extent tree
        // For now, return a dummy block number
        Ok(1024) // First block after superblock
    }

    /// Get block cache (for testing/debugging)
    pub fn cache(&self) -> &BlockCache {
        &self.cache
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_manager_creation() {
        let manager = TreeManager::new();
        assert!(manager.root_tree.is_none());
        assert!(manager.fs_tree.is_none());
        assert!(manager.tree_roots.is_empty());
    }

    #[test]
    fn test_create_inode() {
        let mut manager = TreeManager::new();

        // Can't create inode without initialized tree
        assert!(manager.create_inode(1, 0o755, 1000, 1000).is_err());
    }

    #[test]
    fn test_lookup_dir_entry() {
        let manager = TreeManager::new();

        // Can't lookup without initialized tree
        assert!(manager.lookup_dir_entry(1, "test").is_err());
    }
}
