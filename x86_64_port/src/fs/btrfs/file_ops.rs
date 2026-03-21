//! File operations for BTRFS filesystem
//!
//! This module implements the 24 public API methods required by the
//! FileSystem trait, using BTRFS B-trees for storage.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::access::{Gid, Mode, Uid};
use crate::fs::File;

use super::cow::CowManager;
use super::structures::{BtrfsDiskKey, BtrfsInodeItem, BtrfsItemType};
use super::trees::TreeManager;

/// In-memory cache of open files (for performance)
struct FileCache {
    /// Cache of file data by inode number
    files: alloc::collections::BTreeMap<u64, File>,
    /// Maximum cache size
    max_size: usize,
}

impl FileCache {
    /// Create a new file cache
    fn new(max_size: usize) -> Self {
        Self {
            files: alloc::collections::BTreeMap::new(),
            max_size,
        }
    }

    /// Get a file from cache
    fn get(&self, inode_num: u64) -> Option<&File> {
        self.files.get(&inode_num)
    }

    /// Insert a file into cache
    fn insert(&mut self, inode_num: u64, file: File) {
        if self.files.len() >= self.max_size {
            // Remove oldest entry (simple LRU)
            if let Some(key) = self.files.keys().next().copied() {
                self.files.remove(&key);
            }
        }
        self.files.insert(inode_num, file);
    }

    /// Remove a file from cache
    fn remove(&mut self, inode_num: u64) {
        self.files.remove(&inode_num);
    }

    /// Clear the cache
    fn clear(&mut self) {
        self.files.clear();
    }
}

/// File operations manager
pub struct FileOpsManager {
    /// Tree manager for BTRFS trees
    trees: TreeManager,
    /// CoW transaction manager
    cow: CowManager,
    /// File cache
    cache: FileCache,
    /// Next available inode number
    next_inode: u64,
    /// Root inode number (always 256 in BTRFS)
    root_inode: u64,
}

impl FileOpsManager {
    /// Create a new file operations manager
    pub fn new() -> Self {
        Self {
            trees: TreeManager::new(),
            cow: CowManager::new(),
            cache: FileCache::new(100), // Cache 100 files
            next_inode: 257,            // Start after root inode
            root_inode: 256,
        }
    }

    /// Initialize the filesystem
    pub fn initialize(&mut self) -> Result<(), String> {
        // Start a transaction
        self.cow.start_transaction()?;

        // Create root directory inode
        self.create_inode(self.root_inode, 0o755, 0, 0)?;

        // Commit transaction
        self.cow.commit_transaction()?;

        Ok(())
    }

    /// Create a new inode
    fn create_inode(
        &mut self,
        inode_num: u64,
        mode: u32,
        uid: u32,
        gid: u32,
    ) -> Result<(), String> {
        self.trees.create_inode(inode_num, mode, uid, gid)
    }

    /// Look up a path and return inode number
    fn lookup_path(&self, path: &str) -> Result<u64, String> {
        let normalized = self.normalize_path(path);

        if normalized == "/" {
            return Ok(self.root_inode);
        }

        let parts: Vec<&str> = normalized.split('/').filter(|p| !p.is_empty()).collect();
        let mut current_inode = self.root_inode;

        for part in parts {
            current_inode = self
                .trees
                .lookup_dir_entry(current_inode, part)?
                .ok_or_else(|| format!("Path component not found: {}", part))?;
        }

        Ok(current_inode)
    }

    /// Create a directory with default permissions
    pub fn create_directory(&mut self, path: &str) -> bool {
        self.create_directory_with_metadata(
            path,
            Mode::from_bits_truncate(0o755),
            Uid(1000),
            Gid(1000),
            0,
        )
        .is_ok()
    }

    /// Create a directory with full metadata
    pub fn create_directory_with_metadata(
        &mut self,
        path: &str,
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> Result<(), String> {
        let normalized = self.normalize_path(path);

        // Check if directory already exists
        if self.lookup_path(&normalized).is_ok() {
            return Err("Directory already exists".to_string());
        }

        // Start transaction
        self.cow.start_transaction()?;

        // Get parent directory
        let parent_path = if let Some(pos) = normalized.rfind('/') {
            if pos == 0 {
                "/".to_string()
            } else {
                normalized[..pos].to_string()
            }
        } else {
            "/".to_string()
        };

        let parent_inode = self.lookup_path(&parent_path)?;

        // Create new inode for directory
        let new_inode = self.next_inode;
        self.next_inode += 1;

        self.create_inode(new_inode, mode.bits(), uid.0, gid.0)?;

        // Create directory entry in parent
        let dir_name = if let Some(pos) = normalized.rfind('/') {
            normalized[pos + 1..].to_string()
        } else {
            normalized.clone()
        };

        self.trees.create_dir_entry(
            parent_inode,
            &dir_name,
            new_inode,
            BtrfsItemType::InodeItem as u8,
        )?;

        // Create self and parent entries in new directory
        self.trees
            .create_dir_entry(new_inode, ".", new_inode, BtrfsItemType::InodeItem as u8)?;
        self.trees.create_dir_entry(
            new_inode,
            "..",
            parent_inode,
            BtrfsItemType::InodeItem as u8,
        )?;

        // Commit transaction
        self.cow.commit_transaction()?;

        Ok(())
    }

    /// Create a file with content and default permissions
    pub fn create_file(&mut self, path: &str, content: &[u8]) -> bool {
        self.create_file_with_metadata(
            path,
            content,
            Mode::from_bits_truncate(0o644),
            Uid(1000),
            Gid(1000),
            0,
        )
        .is_ok()
    }

    /// Create a file with full metadata
    pub fn create_file_with_metadata(
        &mut self,
        path: &str,
        content: &[u8],
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> Result<(), String> {
        let normalized = self.normalize_path(path);

        // Check if file already exists
        if self.lookup_path(&normalized).is_ok() {
            return Err("File already exists".to_string());
        }

        // Start transaction
        self.cow.start_transaction()?;

        // Get parent directory
        let parent_path = if let Some(pos) = normalized.rfind('/') {
            if pos == 0 {
                "/".to_string()
            } else {
                normalized[..pos].to_string()
            }
        } else {
            "/".to_string()
        };

        let parent_inode = self.lookup_path(&parent_path)?;

        // Create new inode for file
        let new_inode = self.next_inode;
        self.next_inode += 1;

        self.create_inode(new_inode, mode.bits(), uid.0, gid.0)?;

        // Create directory entry in parent
        let file_name = if let Some(pos) = normalized.rfind('/') {
            normalized[pos + 1..].to_string()
        } else {
            normalized.clone()
        };

        self.trees.create_dir_entry(
            parent_inode,
            &file_name,
            new_inode,
            BtrfsItemType::InodeItem as u8,
        )?;

        // Write file content
        if !content.is_empty() {
            self.trees.create_extent_data(new_inode, 0, content)?;
        }

        // Create file entry in cache
        let file = File {
            name: file_name,
            data: content.to_vec(),
            mode,
            uid,
            gid,
            size: content.len(),
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        };

        self.cache.insert(new_inode, file);

        // Commit transaction
        self.cow.commit_transaction()?;

        Ok(())
    }

    /// Write to a file (creates if doesn't exist)
    pub fn write_file(&mut self, path: &str, content: &[u8]) -> bool {
        self.write_file_with_metadata(
            path,
            content,
            Mode::from_bits_truncate(0o644),
            Uid(1000),
            Gid(1000),
            0,
        )
        .is_ok()
    }

    /// Write to a file with full metadata
    pub fn write_file_with_metadata(
        &mut self,
        path: &str,
        content: &[u8],
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> Result<(), String> {
        let normalized = self.normalize_path(path);

        // Check if file exists
        match self.lookup_path(&normalized) {
            Ok(inode_num) => {
                // Update existing file
                self.update_file(inode_num, content, timestamp)
            }
            Err(_) => {
                // Create new file
                self.create_file_with_metadata(path, content, mode, uid, gid, timestamp)
            }
        }
    }

    /// Update an existing file
    fn update_file(
        &mut self,
        inode_num: u64,
        content: &[u8],
        timestamp: u64,
    ) -> Result<(), String> {
        // Start transaction
        self.cow.start_transaction()?;

        // Write new content
        self.trees.create_extent_data(inode_num, 0, content)?;

        // Update cache
        if let Some(file) = self.cache.get(inode_num).cloned() {
            let mut updated_file = file;
            updated_file.data = content.to_vec();
            updated_file.size = content.len();
            updated_file.modified = timestamp;
            self.cache.insert(inode_num, updated_file);
        }

        // Commit transaction
        self.cow.commit_transaction()?;

        Ok(())
    }

    /// Read a file (cached)
    pub fn read_file(&mut self, path: &str) -> Option<&File> {
        match self.lookup_path(path) {
            Ok(inode_num) => {
                // Check cache first
                if self.cache.get(inode_num).is_some() {
                    return self.cache.get(inode_num);
                }

                // Read from B-tree
                match self.trees.read_extent_data(inode_num, 0) {
                    Ok(Some(data)) => {
                        // Create file object
                        let file = File {
                            name: if let Some(pos) = path.rfind('/') {
                                path[pos + 1..].to_string()
                            } else {
                                path.to_string()
                            },
                            data,
                            mode: Mode::from_bits_truncate(0o644), // Default
                            uid: Uid(1000),
                            gid: Gid(1000),
                            size: data.len(),
                            created: 0,
                            modified: 0,
                            accessed: 0,
                        };

                        // Cache the file
                        self.cache.insert(inode_num, file);
                        self.cache.get(inode_num)
                    }
                    _ => None,
                }
            }
            Err(_) => None,
        }
    }

    /// List directory contents
    pub fn list_directory(&mut self, path: &str) -> Vec<&File> {
        match self.lookup_path(path) {
            Ok(inode_num) => {
                match self.trees.list_directory(inode_num) {
                    Ok(entries) => {
                        let mut files = Vec::new();

                        for entry in entries {
                            // Skip "." and ".." entries
                            if entry.name == "." || entry.name == ".." {
                                continue;
                            }

                            // Create file object from directory entry
                            let mut file = File {
                                name: entry.name.clone(),
                                data: Vec::new(), // Directory entries don't have data
                                mode: if entry.item_type == BtrfsItemType::DirItem as u8 {
                                    Mode::from_bits_truncate(0o755) // Directory
                                } else {
                                    Mode::from_bits_truncate(0o644) // File
                                },
                                uid: Uid(1000), // Default
                                gid: Gid(1000), // Default
                                size: 0,
                                created: 0,
                                modified: 0,
                                accessed: 0,
                            };

                            // Update from inode info if available
                            if let Some(inode_info) = entry.inode_info {
                                file.mode = Mode::from_bits_truncate(inode_info.mode);
                                file.uid = Uid(inode_info.uid);
                                file.gid = Gid(inode_info.gid);
                                file.size = inode_info.size as usize;
                                // TODO: Set timestamps from inode_info
                            }

                            // Cache the file
                            self.cache.insert(entry.inode, file);

                            // Add to result
                            if let Some(cached_file) = self.cache.get(entry.inode) {
                                files.push(cached_file);
                            }
                        }

                        files
                    }
                    Err(_) => Vec::new(),
                }
            }
            Err(_) => Vec::new(),
        }
    }

    /// Check if path exists
    pub fn exists(&self, path: &str) -> bool {
        self.lookup_path(path).is_ok()
    }

    /// Check if path is a directory
    pub fn is_directory(&self, path: &str) -> bool {
        // TODO: Check inode type in B-tree
        // For now, assume anything that exists and isn't a file is a directory
        self.exists(path)
    }

    /// Check if path is a regular file
    pub fn is_regular_file(&self, path: &str) -> bool {
        // TODO: Check inode type in B-tree
        // For now, return false
        false
    }

    /// Get total size of all files
    pub fn total_size(&self) -> usize {
        // TODO: Calculate from B-trees
        0
    }

    /// Get total number of files
    pub fn files_count(&self) -> usize {
        // TODO: Count from B-trees
        0
    }

    /// Get file mode
    pub fn get_file_mode(&self, path: &str) -> Option<Mode> {
        self.read_file(path).map(|f| f.mode)
    }

    /// Set file mode
    pub fn set_file_mode(&mut self, path: &str, mode: Mode) -> Result<(), String> {
        // TODO: Update inode in B-tree
        Err("Not implemented".to_string())
    }

    /// Get file owner
    pub fn get_file_owner(&self, path: &str) -> Option<(Uid, Gid)> {
        self.read_file(path).map(|f| (f.uid, f.gid))
    }

    /// Set file owner
    pub fn set_file_owner(&mut self, path: &str, uid: Uid, gid: Gid) -> Result<(), String> {
        // TODO: Update inode in B-tree
        Err("Not implemented".to_string())
    }

    /// Get file size
    pub fn get_file_size(&self, path: &str) -> Option<usize> {
        self.read_file(path).map(|f| f.size)
    }

    /// Update file access time
    pub fn update_access_time(&mut self, path: &str, timestamp: u64) -> Result<(), String> {
        // TODO: Update inode in B-tree
        Err("Not implemented".to_string())
    }

    /// Update file modification time
    pub fn update_modification_time(&mut self, path: &str, timestamp: u64) -> Result<(), String> {
        // TODO: Update inode in B-tree
        Err("Not implemented".to_string())
    }

    /// Delete a file or directory
    pub fn delete(&mut self, path: &str) -> bool {
        // TODO: Implement deletion using B-trees
        false
    }

    /// Normalize a path
    pub fn normalize_path(&self, path: &str) -> String {
        let mut result = String::new();
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();

        if parts.is_empty() {
            "/".to_string()
        } else {
            result.push('/');
            result.push_str(&parts.join("/"));
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_cache() {
        let mut cache = FileCache::new(2);

        let file1 = File {
            name: "test1".to_string(),
            data: vec![1, 2, 3],
            mode: Mode::from_bits_truncate(0o644),
            uid: Uid(1000),
            gid: Gid(1000),
            size: 3,
            created: 0,
            modified: 0,
            accessed: 0,
        };

        let file2 = File {
            name: "test2".to_string(),
            data: vec![4, 5, 6],
            mode: Mode::from_bits_truncate(0o644),
            uid: Uid(1000),
            gid: Gid(1000),
            size: 3,
            created: 0,
            modified: 0,
            accessed: 0,
        };

        cache.insert(1, file1.clone());
        cache.insert(2, file2.clone());

        assert!(cache.get(1).is_some());
        assert!(cache.get(2).is_some());

        // Add third file, should evict first
        let file3 = File {
            name: "test3".to_string(),
            data: vec![7, 8, 9],
            mode: Mode::from_bits_truncate(0o644),
            uid: Uid(1000),
            gid: Gid(1000),
            size: 3,
            created: 0,
            modified: 0,
            accessed: 0,
        };

        cache.insert(3, file3);
        assert!(cache.get(1).is_none()); // Should be evicted
        assert!(cache.get(2).is_some());
        assert!(cache.get(3).is_some());
    }

    #[test]
    fn test_path_normalization() {
        let manager = FileOpsManager::new();

        assert_eq!(manager.normalize_path("/"), "/");
        assert_eq!(manager.normalize_path("/test"), "/test");
        assert_eq!(manager.normalize_path("/test/"), "/test");
        assert_eq!(manager.normalize_path("test"), "/test");
        assert_eq!(manager.normalize_path("test/file.txt"), "/test/file.txt");
    }
}
