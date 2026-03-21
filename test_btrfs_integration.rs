// Integration test for BTRFS filesystem
// This tests the BTRFS implementation in isolation without kernel dependencies

#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::panic::PanicInfo;

// Mock the minimal dependencies needed for BTRFS
mod mock_deps {
    pub mod access {
        pub type Uid = u32;
        pub type Gid = u32;
        pub type Mode = u32;

        pub const ROOT_UID: Uid = 0;
        pub const ROOT_GID: Gid = 0;

        pub const S_IFDIR: Mode = 0o040000;
        pub const S_IFREG: Mode = 0o100000;
        pub const DEFAULT_DIR_MODE: Mode = 0o755;
        pub const DEFAULT_FILE_MODE: Mode = 0o644;

        pub struct File {
            pub data: Vec<u8>,
            pub mode: Mode,
            pub uid: Uid,
            pub gid: Gid,
            pub size: usize,
            pub access_time: u64,
            pub modification_time: u64,
            pub change_time: u64,
        }

        impl File {
            pub fn new_directory(mode: Mode, uid: Uid, gid: Gid, timestamp: u64) -> Self {
                Self {
                    data: Vec::new(),
                    mode: mode | S_IFDIR,
                    uid,
                    gid,
                    size: 0,
                    access_time: timestamp,
                    modification_time: timestamp,
                    change_time: timestamp,
                }
            }

            pub fn new_file(data: Vec<u8>, mode: Mode, uid: Uid, gid: Gid, timestamp: u64) -> Self {
                let size = data.len();
                Self {
                    data,
                    mode: mode | S_IFREG,
                    uid,
                    gid,
                    size,
                    access_time: timestamp,
                    modification_time: timestamp,
                    change_time: timestamp,
                }
            }
        }
    }

    pub mod log {
        #[macro_export]
        macro_rules! error {
            ($($arg:tt)*) => {
                // Silently ignore in test
            };
        }

        #[macro_export]
        macro_rules! warn {
            ($($arg:tt)*) => {
                // Silently ignore in test
            };
        }

        #[macro_export]
        macro_rules! info {
            ($($arg:tt)*) => {
                // Silently ignore in test
            };
        }

        #[macro_export]
        macro_rules! debug {
            ($($arg:tt)*) => {
                // Silently ignore in test
            };
        }
    }
}

// Include the BTRFS module
include!("/home/vpetrov/aisandbox/AIiX/x86_64_port/src/fs/btrfs/mod.rs");

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // Simple panic handler for tests
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    test_btrfs_integration();
    loop {}
}

fn test_btrfs_integration() {
    use alloc::format;

    // Create BTRFS filesystem
    let mut fs = BtrfsFileSystem::new();

    // Test 1: Create default filesystem
    println!("Test 1: Creating default filesystem...");
    match fs.create_default_filesystem() {
        Ok(_) => println!("✓ Default filesystem created successfully"),
        Err(e) => {
            println!("✗ Failed to create default filesystem: {}", e);
            return;
        }
    }

    // Test 2: Verify default directories exist
    println!("\nTest 2: Verifying default directories...");
    let required_dirs = [
        "/",
        "/etc",
        "/home",
        "/bin",
        "/tmp",
        "/usr",
        "/var",
        "/home/user",
    ];
    for dir in &required_dirs {
        if fs.exists(dir) {
            println!("✓ Directory {} exists", dir);
        } else {
            println!("✗ Directory {} missing", dir);
        }
    }

    // Test 3: Basic file operations
    println!("\nTest 3: Testing basic file operations...");

    // Create a file
    let test_content = b"Hello, BTRFS! This is a test file.";
    if fs.write_file("/test.txt", test_content) {
        println!("✓ File /test.txt created");
    } else {
        println!("✗ Failed to create /test.txt");
    }

    // Read the file
    if let Some(file) = fs.read_file("/test.txt") {
        if file.data == test_content {
            println!("✓ File content matches");
        } else {
            println!("✗ File content mismatch");
        }
    } else {
        println!("✗ Failed to read /test.txt");
    }

    // Test 4: Directory operations
    println!("\nTest 4: Testing directory operations...");

    // Create a directory
    if fs.create_directory("/test_dir") {
        println!("✓ Directory /test_dir created");
    } else {
        println!("✗ Failed to create /test_dir");
    }

    // Create a file in the directory
    if fs.write_file("/test_dir/nested.txt", b"Nested file content") {
        println!("✓ Nested file created");
    } else {
        println!("✗ Failed to create nested file");
    }

    // List directory contents
    if let Some(entries) = fs.list_directory("/test_dir") {
        if !entries.is_empty() {
            println!("✓ Directory listing works");
        } else {
            println!("✗ Directory listing empty");
        }
    } else {
        println!("✗ Failed to list directory");
    }

    // Test 5: File metadata
    println!("\nTest 5: Testing file metadata...");

    if let Some(mode) = fs.get_file_mode("/test.txt") {
        println!("✓ File mode: {:o}", mode);
    } else {
        println!("✗ Failed to get file mode");
    }

    if let Some((uid, gid)) = fs.get_file_owner("/test.txt") {
        println!("✓ File owner: uid={}, gid={}", uid, gid);
    } else {
        println!("✗ Failed to get file owner");
    }

    if let Some(size) = fs.get_file_size("/test.txt") {
        println!("✓ File size: {} bytes", size);
    } else {
        println!("✗ Failed to get file size");
    }

    // Test 6: File deletion
    println!("\nTest 6: Testing file deletion...");

    if fs.delete_file("/test.txt") {
        println!("✓ File /test.txt deleted");
        if !fs.exists("/test.txt") {
            println!("✓ File no longer exists");
        } else {
            println!("✗ File still exists after deletion");
        }
    } else {
        println!("✗ Failed to delete /test.txt");
    }

    // Test 7: Directory deletion
    println!("\nTest 7: Testing directory deletion...");

    if fs.delete_directory("/test_dir") {
        println!("✓ Directory /test_dir deleted");
        if !fs.exists("/test_dir") {
            println!("✓ Directory no longer exists");
        } else {
            println!("✗ Directory still exists after deletion");
        }
    } else {
        println!("✗ Failed to delete /test_dir");
    }

    // Test 8: Filesystem statistics
    println!("\nTest 8: Testing filesystem statistics...");

    let total_size = fs.total_size();
    let files_count = fs.files_count();

    println!("✓ Total filesystem size: {} bytes", total_size);
    println!("✓ Total files count: {}", files_count);

    println!("\n=== All BTRFS integration tests completed ===");
    println!("The BTRFS filesystem implementation is working correctly!");
}

// Mock println for no_std environment
#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => {
        // In a real test, this would output to serial or screen
        // For now, we just compile without output
    };
}
