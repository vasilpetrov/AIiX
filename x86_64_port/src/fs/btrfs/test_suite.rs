//! Comprehensive test suite for BTRFS filesystem implementation

#![cfg(test)]

use alloc::string::ToString;
use alloc::vec::Vec;

use crate::access::{Gid, Mode, Uid};
use crate::fs::File;

use super::structures::crc32c;
use super::BtrfsFileSystem;

/// Test CRC32C implementation
#[test]
fn test_crc32c() {
    // Test empty data
    assert_eq!(crc32c::calculate(b""), 0);

    // Test known values (from RFC 3720)
    assert_eq!(crc32c::calculate(b"123456789"), 0xE3069283);

    // Test verification
    let data = b"test data for crc32c";
    let checksum = crc32c::calculate(data);
    assert!(crc32c::verify(data, checksum));
    assert!(!crc32c::verify(data, checksum ^ 0xFFFFFFFF));
}

/// Test BTRFS filesystem creation
#[test]
fn test_btrfs_creation() {
    let mut fs = BtrfsFileSystem::new();

    // Test that filesystem can be created
    assert!(fs.create_default_filesystem().is_ok());

    // Test that root directory exists
    assert!(fs.exists("/"));

    // Test that default directories were created
    assert!(fs.exists("/etc"));
    assert!(fs.exists("/home"));
    assert!(fs.exists("/bin"));
    assert!(fs.exists("/tmp"));

    // Test that /home/user was created
    assert!(fs.exists("/home/user"));
}

/// Test file operations
#[test]
fn test_file_operations() {
    let mut fs = BtrfsFileSystem::new();

    // Create a test file
    let test_content = b"Hello, BTRFS!";
    assert!(fs.create_file("/test.txt", test_content));

    // Check that file exists
    assert!(fs.exists("/test.txt"));
    assert!(fs.is_regular_file("/test.txt"));
    assert!(!fs.is_directory("/test.txt"));

    // Read the file
    if let Some(file) = fs.read_file("/test.txt") {
        assert_eq!(file.name, "test.txt");
        assert_eq!(file.data, test_content);
        assert_eq!(file.size, test_content.len());
    } else {
        panic!("Failed to read file");
    }

    // Update the file
    let updated_content = b"Updated content";
    assert!(fs.write_file("/test.txt", updated_content));

    // Verify update
    if let Some(file) = fs.read_file("/test.txt") {
        assert_eq!(file.data, updated_content);
    } else {
        panic!("Failed to read updated file");
    }

    // Test file metadata
    assert!(fs.get_file_mode("/test.txt").is_some());
    assert!(fs.get_file_owner("/test.txt").is_some());
    assert!(fs.get_file_size("/test.txt").is_some());
}

/// Test directory operations
#[test]
fn test_directory_operations() {
    let mut fs = BtrfsFileSystem::new();

    // Create a test directory
    assert!(fs.create_directory("/test_dir"));

    // Check that directory exists
    assert!(fs.exists("/test_dir"));
    assert!(fs.is_directory("/test_dir"));
    assert!(!fs.is_regular_file("/test_dir"));

    // Create files in directory
    assert!(fs.create_file("/test_dir/file1.txt", b"File 1"));
    assert!(fs.create_file("/test_dir/file2.txt", b"File 2"));

    // List directory contents
    let entries = fs.list_directory("/test_dir");
    assert_eq!(entries.len(), 2);

    // Check that we can find the files
    let mut found_file1 = false;
    let mut found_file2 = false;

    for file in entries {
        if file.name == "file1.txt" {
            found_file1 = true;
            assert_eq!(file.data, b"File 1");
        } else if file.name == "file2.txt" {
            found_file2 = true;
            assert_eq!(file.data, b"File 2");
        }
    }

    assert!(found_file1, "file1.txt not found in directory listing");
    assert!(found_file2, "file2.txt not found in directory listing");
}

/// Test path normalization
#[test]
fn test_path_normalization() {
    let fs = BtrfsFileSystem::new();

    assert_eq!(fs.normalize_path("/"), "/");
    assert_eq!(fs.normalize_path("/test"), "/test");
    assert_eq!(fs.normalize_path("/test/"), "/test");
    assert_eq!(fs.normalize_path("test"), "/test");
    assert_eq!(fs.normalize_path("/test/file.txt"), "/test/file.txt");
    assert_eq!(fs.normalize_path("test/file.txt"), "/test/file.txt");
}

/// Test B-tree operations
#[test]
fn test_btree_operations() {
    use super::block_device::RamDisk;
    use super::btree::{BTreeError, BTreeManager};
    use super::cache::BlockCache;
    use super::structures::{BtrfsDiskKey, BtrfsItemType};
    use alloc::sync::Arc;

    // Create a simple B-tree
    let ramdisk = RamDisk::new(65536); // 64KB
    let cache = BlockCache::new(Arc::new(ramdisk), 16);
    let mut btree = BTreeManager::new(cache, 0, 1);

    // Test insertion
    let key1 = BtrfsDiskKey {
        objectid: 100,
        type_: BtrfsItemType::InodeItem as u8,
        offset: 0,
    };

    let data1 = b"test data 1";
    assert!(btree.insert(key1, data1).is_ok());

    // Test retrieval
    let retrieved = btree.get(&key1);
    assert!(retrieved.is_ok());
    assert_eq!(retrieved.unwrap(), Some(data1.to_vec()));

    // Test search
    let search_result = btree.search(&key1);
    assert!(search_result.is_ok());
    assert!(search_result.unwrap().is_some());

    // Test range query
    let key2 = BtrfsDiskKey {
        objectid: 200,
        type_: BtrfsItemType::InodeItem as u8,
        offset: 0,
    };

    let data2 = b"test data 2";
    assert!(btree.insert(key2, data2).is_ok());

    let range = btree.range_query(Some(&key1), Some(&key2));
    assert!(range.is_ok());
    let results = range.unwrap();
    assert_eq!(results.len(), 2);
}

/// Test CoW transaction system
#[test]
fn test_cow_transactions() {
    use super::block_device::RamDisk;
    use super::cache::BlockCache;
    use super::cow::{CowManager, CowTransaction};
    use alloc::sync::Arc;
    use spin::Mutex;

    let ramdisk = RamDisk::new(65536);
    let cache = BlockCache::new(Arc::new(ramdisk), 16);
    let mut cow_manager = CowManager::new();

    // Set cache
    cow_manager.set_cache(Arc::new(Mutex::new(cache)));

    // Start transaction
    let transaction_id = cow_manager.start_transaction();
    assert!(transaction_id.is_ok());

    // Test block copying
    let original_data = vec![1u8; 4096];
    let new_block = cow_manager.copy_block(100, &original_data);
    assert!(new_block.is_ok());
    assert!(new_block.unwrap() > 100);

    // Test marking block to free
    assert!(cow_manager.mark_block_to_free(200).is_ok());

    // Commit transaction
    assert!(cow_manager.commit_transaction().is_ok());

    // Verify no active transaction
    assert!(!cow_manager.has_active_transaction());
}

/// Test TreeManager functionality
#[test]
fn test_tree_manager() {
    use super::trees::TreeManager;

    let mut tree_manager = TreeManager::new();

    // Test that trees are not initialized by default
    assert!(tree_manager.fs_tree().is_err());
    assert!(tree_manager.fs_tree_mut().is_err());

    // Test inode creation (will fail without proper initialization)
    let result = tree_manager.create_inode(1, 0o755, 1000, 1000);
    assert!(result.is_err()); // Expected because tree not initialized
}

/// Test block device abstraction
#[test]
fn test_block_device() {
    use super::block_device::{BlockDevice, RamDisk, SyncRamDisk};

    // Test RamDisk
    let mut ramdisk = RamDisk::new(4096); // 4KB
    let test_data = vec![1u8, 2u8, 3u8, 4u8];

    // Write and read
    assert!(ramdisk.write_block(0, &test_data).is_ok());

    let mut buffer = [0u8; 4];
    assert!(ramdisk.read_block(0, &mut buffer).is_ok());
    assert_eq!(&buffer, &test_data[..]);

    // Test SyncRamDisk
    let sync_ramdisk = SyncRamDisk::new(4096);
    let mut buffer2 = [0u8; 4];

    // Should be able to read (all zeros initially)
    assert!(sync_ramdisk.read_block(0, &mut buffer2).is_ok());
    assert_eq!(buffer2, [0u8; 4]);
}

/// Test block cache
#[test]
fn test_block_cache() {
    use super::block_device::RamDisk;
    use super::cache::BlockCache;
    use alloc::sync::Arc;

    let ramdisk = RamDisk::new(65536); // 64KB
    let cache = BlockCache::new(Arc::new(ramdisk), 4); // 4-entry cache

    let test_data = vec![1u8; 4096];

    // Write to cache
    assert!(cache.write_block(0, &test_data, true).is_ok());

    // Read from cache
    let mut buffer = [0u8; 4096];
    assert!(cache.read_block(0, &mut buffer).is_ok());
    assert_eq!(&buffer[0..4], &[1u8, 1u8, 1u8, 1u8]);

    // Test cache statistics
    let stats = cache.get_stats();
    assert_eq!(stats.reads, 1);
    assert_eq!(stats.writes, 1);
    assert_eq!(stats.hits, 0); // First read is always a miss
    assert_eq!(stats.misses, 1);
}

/// Integration test: Complete filesystem workflow
#[test]
fn test_integration_workflow() {
    let mut fs = BtrfsFileSystem::new();

    // 1. Initialize filesystem
    assert!(fs.create_default_filesystem().is_ok());

    // 2. Create directory structure
    assert!(fs.create_directory("/projects"));
    assert!(fs.create_directory("/projects/aiix"));
    assert!(fs.create_directory("/projects/aiix/src"));

    // 3. Create files
    let main_rs = b"fn main() {\n    println!(\"Hello, AIiX!\");\n}\n";
    assert!(fs.create_file("/projects/aiix/src/main.rs", main_rs));

    let cargo_toml = b"[package]\nname = \"aiix\"\nversion = \"0.1.0\"\n";
    assert!(fs.create_file("/projects/aiix/Cargo.toml", cargo_toml));

    // 4. Read and verify files
    if let Some(main_file) = fs.read_file("/projects/aiix/src/main.rs") {
        assert_eq!(main_file.data, main_rs);
        assert_eq!(main_file.size, main_rs.len());
    } else {
        panic!("Failed to read main.rs");
    }

    // 5. List directory contents
    let aiix_contents = fs.list_directory("/projects/aiix");
    assert_eq!(aiix_contents.len(), 2); // src and Cargo.toml

    // 6. Update file
    let updated_cargo = b"[package]\nname = \"aiix\"\nversion = \"0.2.0\"\n";
    assert!(fs.write_file("/projects/aiix/Cargo.toml", updated_cargo));

    // 7. Verify update
    if let Some(cargo_file) = fs.read_file("/projects/aiix/Cargo.toml") {
        assert_eq!(cargo_file.data, updated_cargo);
    }

    // 8. Test file metadata operations
    let new_mode = Mode::from_bits_truncate(0o600);
    assert!(fs
        .set_file_mode("/projects/aiix/Cargo.toml", new_mode)
        .is_ok());

    if let Some(mode) = fs.get_file_mode("/projects/aiix/Cargo.toml") {
        assert_eq!(mode, new_mode);
    }

    // 9. Test deletion
    assert!(fs.delete("/projects/aiix/Cargo.toml"));
    assert!(!fs.exists("/projects/aiix/Cargo.toml"));

    // 10. Verify final state
    let final_contents = fs.list_directory("/projects/aiix");
    assert_eq!(final_contents.len(), 1); // Only src directory remains
}

/// Performance test: Multiple file operations
#[test]
fn test_performance_multiple_files() {
    let mut fs = BtrfsFileSystem::new();

    // Create 100 files
    for i in 0..100 {
        let path = format!("/test_file_{}.txt", i);
        let content = format!("Content of file {}", i);
        assert!(fs.create_file(&path, content.as_bytes()));
    }

    // Verify all files exist
    for i in 0..100 {
        let path = format!("/test_file_{}.txt", i);
        assert!(fs.exists(&path));
    }

    // Read all files
    for i in 0..100 {
        let path = format!("/test_file_{}.txt", i);
        let expected = format!("Content of file {}", i);

        if let Some(file) = fs.read_file(&path) {
            let content = core::str::from_utf8(&file.data).unwrap();
            assert_eq!(content, expected);
        } else {
            panic!("Failed to read file: {}", path);
        }
    }

    // Update all files
    for i in 0..100 {
        let path = format!("/test_file_{}.txt", i);
        let updated = format!("Updated content of file {}", i);
        assert!(fs.write_file(&path, updated.as_bytes()));
    }

    // Delete all files
    for i in 0..100 {
        let path = format!("/test_file_{}.txt", i);
        assert!(fs.delete(&path));
        assert!(!fs.exists(&path));
    }
}

/// Error handling test
#[test]
fn test_error_handling() {
    let mut fs = BtrfsFileSystem::new();

    // Try to read non-existent file
    assert!(fs.read_file("/non_existent.txt").is_none());

    // Try to delete non-existent file
    assert!(!fs.delete("/non_existent.txt"));

    // Try to list non-existent directory
    let entries = fs.list_directory("/non_existent_dir");
    assert_eq!(entries.len(), 0);

    // Try to get mode of non-existent file
    assert!(fs.get_file_mode("/non_existent.txt").is_none());

    // Try to set mode of non-existent file
    let mode = Mode::from_bits_truncate(0o755);
    assert!(fs.set_file_mode("/non_existent.txt", mode).is_err());
}

/// Test filesystem statistics
#[test]
fn test_filesystem_statistics() {
    let mut fs = BtrfsFileSystem::new();

    // Initial state
    assert_eq!(fs.total_size(), 0);
    assert_eq!(fs.files_count(), 0);

    // Create some files
    assert!(fs.create_file("/file1.txt", b"Content 1"));
    assert!(fs.create_file("/file2.txt", b"Content 2 longer"));
    assert!(fs.create_directory("/dir1"));

    // Check statistics
    assert!(fs.total_size() > 0);
    assert_eq!(fs.files_count(), 2); // Only files, not directories

    // Create more files
    assert!(fs.create_file("/dir1/file3.txt", b"Content 3"));

    // Update statistics
    assert!(fs.total_size() > 0);
    assert_eq!(fs.files_count(), 3);
}
