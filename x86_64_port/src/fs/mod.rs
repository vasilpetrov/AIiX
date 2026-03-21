//! Simple in-memory filesystem for AIiX

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use lazy_static::lazy_static;
use spin::Mutex;

use crate::access::checker::{check_permission, AccessType};
use crate::access::current::get_current_context;
use crate::access::{Gid, Mode, Uid, ROOT_GID, ROOT_UID};
use crate::access::{DEFAULT_DIR_MODE, DEFAULT_FILE_MODE, S_IFDIR, S_IFREG};

/// Common filesystem trait for both in-memory and BTRFS implementations
pub trait FileSystemTrait {
    /// Create a directory with default permissions
    fn create_directory(&mut self, path: &str) -> bool;

    /// Create a file with content and default permissions
    fn create_file(&mut self, path: &str, content: &[u8]) -> bool;

    /// Create a directory with full metadata
    fn create_directory_with_metadata(
        &mut self,
        path: &str,
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> bool;

    /// Create a file with full metadata
    fn create_file_with_metadata(
        &mut self,
        path: &str,
        content: &[u8],
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> bool;

    /// Write to a file (creates if doesn't exist) with default permissions
    fn write_file(&mut self, path: &str, content: &[u8]) -> bool;

    /// Write to a file with full metadata
    fn write_file_with_metadata(
        &mut self,
        path: &str,
        content: &[u8],
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> bool;

    /// Read a file
    fn read_file(&mut self, path: &str) -> Option<&File>;

    /// List directory contents
    fn list_directory(&mut self, path: &str) -> Vec<&File>;

    /// Check if path exists
    fn exists(&self, path: &str) -> bool;

    /// Check if path is a directory
    fn is_directory(&self, path: &str) -> bool;

    /// Check if path is a regular file
    fn is_regular_file(&self, path: &str) -> bool;

    /// Get total size of all files in filesystem
    fn total_size(&self) -> usize;

    /// Get total number of files in filesystem
    fn files_count(&self) -> usize;

    /// Get file mode (permissions)
    fn get_file_mode(&self, path: &str) -> Option<Mode>;

    /// Set file mode (permissions)
    fn set_file_mode(&mut self, path: &str, mode: Mode) -> Result<(), String>;

    /// Get file owner (UID, GID)
    fn get_file_owner(&self, path: &str) -> Option<(Uid, Gid)>;

    /// Set file owner (UID, GID)
    fn set_file_owner(&mut self, path: &str, uid: Uid, gid: Gid) -> Result<(), String>;

    /// Get file size
    fn get_file_size(&self, path: &str) -> Option<usize>;

    /// Update file access time
    fn update_access_time(&mut self, path: &str, timestamp: u64) -> Result<(), String>;

    /// Update file modification time
    fn update_modification_time(&mut self, path: &str, timestamp: u64) -> Result<(), String>;

    /// Delete a file or directory
    fn delete(&mut self, path: &str) -> bool;

    /// Normalize a path
    fn normalize_path(&self, path: &str) -> String;
}

/// File entry in the filesystem
#[derive(Debug, Clone)]
pub struct File {
    /// File name
    pub name: String,
    /// File contents
    pub data: Vec<u8>,
    /// File type and permissions
    pub mode: Mode,
    /// Owner user ID
    pub uid: Uid,
    /// Owner group ID
    pub gid: Gid,
    /// File size in bytes
    pub size: usize,
    /// Creation timestamp (simplified)
    pub created: u64,
    /// Last modification timestamp
    pub modified: u64,
    /// Last access timestamp
    pub accessed: u64,
}

/// Simple in-memory filesystem
pub struct FileSystem {
    /// Files indexed by path
    files: BTreeMap<String, File>,
}

impl FileSystem {
    /// Create a new filesystem with default files
    pub fn new() -> Self {
        let mut fs = FileSystem {
            files: BTreeMap::new(),
        };

        // Get current timestamp (simplified - just incrementing counter)
        let mut timestamp = 1000;

        // During filesystem initialization, we need to bypass permission checks
        // because the current context might not be properly set up yet.
        // We'll create files/directories directly in the BTreeMap.

        // Create root directory
        fs.files.insert(
            "/".to_string(),
            File {
                name: "/".to_string(),
                data: Vec::new(),
                mode: S_IFDIR | DEFAULT_DIR_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        // Create some default directories
        let directories = ["/bin", "/etc", "/home", "/tmp", "/usr", "/var"];
        for dir in directories.iter() {
            fs.files.insert(
                dir.to_string(),
                File {
                    name: dir.to_string(),
                    data: Vec::new(),
                    mode: S_IFDIR | DEFAULT_DIR_MODE,
                    uid: ROOT_UID,
                    gid: ROOT_GID,
                    size: 0,
                    created: timestamp,
                    modified: timestamp,
                    accessed: timestamp,
                },
            );
            timestamp += 1;
        }

        // Create /home/user directory
        fs.files.insert(
            "/home/user".to_string(),
            File {
                name: "/home/user".to_string(),
                data: Vec::new(),
                mode: S_IFDIR | DEFAULT_DIR_MODE,
                uid: 1000, // user UID
                gid: 1000, // user GID
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        // Create some default files
        fs.files.insert("/README.md".to_string(), File {
            name: "/README.md".to_string(),
            data: b"# AIiX Operating System\n\nA microkernel OS for x86_64 with UEFI boot\nFeatures:\n- UEFI bootloader\n- AIsh shell\n- Paging and memory management\n- Process scheduler\n- IPC mechanism\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        fs.files.insert(
            "/etc/config.txt".to_string(),
            File {
                name: "/etc/config.txt".to_string(),
                data: b"kernel_version=1.0.10\narchitecture=x86_64\nboot_mode=uefi\nshell=aish\n"
                    .to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        fs.files.insert("/etc/motd".to_string(), File {
            name: "/etc/motd".to_string(),
            data: b"================================================\n   _    ___ ___ ___  __  __ \n  /_\\  |_ _|_ _/ _ \\|  \\/  |\n / _ \\  | | | | (_) | |\\/| |\n/_/ \\_\\|___|___\\___/|_|  |_|\n================================================\nThis is AIiX, fully vibecoded OS in rust. TY Linus!\n================================================\n\n      \\   /\n       .-.\n    --(   )--\n       `-'\n      /   \\\n     AIiX v1.0.10 \"Bugfixes & Stability\"\n\nType 'help' for available commands.\nHave fun exploring!\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        fs.files.insert(
            "/etc/hostname".to_string(),
            File {
                name: "/etc/hostname".to_string(),
                data: b"aiix\n".to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        // Create test files for Phase 4 commands (tail, wc, grep)

        // Test file for tail and wc commands
        fs.files.insert("/test_log.txt".to_string(), File {
            name: "/test_log.txt".to_string(),
            data: b"2025-03-20 10:00:00 System booted successfully\n2025-03-20 10:01:00 User login: root\n2025-03-20 10:02:00 Process scheduler started\n2025-03-20 10:03:00 Filesystem initialized\n2025-03-20 10:04:00 Network interface up\n2025-03-20 10:05:00 Shell started\n2025-03-20 10:06:00 Command executed: ls\n2025-03-20 10:07:00 Command executed: help\n2025-03-20 10:08:00 Command executed: grep\n2025-03-20 10:09:00 Command executed: tail\n2025-03-20 10:10:00 Command executed: wc\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Test file for grep command (contains various patterns)
        fs.files.insert("/sample_text.txt".to_string(), File {
            name: "/sample_text.txt".to_string(),
            data: b"The quick brown fox jumps over the lazy dog.\nThis is a test file for the grep command.\nIt contains multiple lines with different patterns.\nERROR: Something went wrong at line 42.\nWARNING: This is just a warning message.\nINFO: System is running normally.\nDEBUG: Detailed debug information here.\nAnother line with the word test in it.\nFinal line of the sample text file.\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Test file with many lines for tail command
        fs.files.insert("/large_file.txt".to_string(), File {
            name: "/large_file.txt".to_string(),
            data: b"Line 1\nLine 2\nLine 3\nLine 4\nLine 5\nLine 6\nLine 7\nLine 8\nLine 9\nLine 10\nLine 11\nLine 12\nLine 13\nLine 14\nLine 15\nLine 16\nLine 17\nLine 18\nLine 19\nLine 20\nLine 21\nLine 22\nLine 23\nLine 24\nLine 25\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Create test files for Phase 5 commands (diff, sort, uniq)

        // Test files for diff command
        fs.files.insert("/file1.txt".to_string(), File {
            name: "/file1.txt".to_string(),
            data: b"Line 1: This is the first file\nLine 2: It has some content\nLine 3: With multiple lines\nLine 4: For testing diff command\nLine 5: This line is unique to file1\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        fs.files.insert("/file2.txt".to_string(), File {
            name: "/file2.txt".to_string(),
            data: b"Line 1: This is the second file\nLine 2: It has some content\nLine 3: With multiple lines\nLine 4: For testing diff command\nLine 5: This line is unique to file2\nLine 6: Added extra line here\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Test file for sort command
        fs.files.insert(
            "/unsorted.txt".to_string(),
            File {
                name: "/unsorted.txt".to_string(),
                data: b"banana\napple\ncherry\ndate\nfig\nelderberry\ngrape\n".to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        // Test file for uniq command (with duplicates)
        fs.files.insert("/with_duplicates.txt".to_string(), File {
            name: "/with_duplicates.txt".to_string(),
            data: b"apple\napple\nbanana\ncherry\ncherry\ncherry\ndate\nelderberry\nfig\nfig\ngrape\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Numeric test file for sort -n
        fs.files.insert(
            "/numbers.txt".to_string(),
            File {
                name: "/numbers.txt".to_string(),
                data: b"100\n10\n5\n50\n1\n25\n75\n".to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        // Create test files for Phase 6 commands (find, sed)

        // Test directory structure for find command
        fs.files.insert(
            "/test_dir".to_string(),
            File {
                name: "/test_dir".to_string(),
                data: Vec::new(),
                mode: S_IFDIR | DEFAULT_DIR_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        fs.files.insert(
            "/test_dir/subdir".to_string(),
            File {
                name: "/test_dir/subdir".to_string(),
                data: Vec::new(),
                mode: S_IFDIR | DEFAULT_DIR_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        // Test files for find command with various extensions
        fs.files.insert(
            "/test_dir/file1.txt".to_string(),
            File {
                name: "/test_dir/file1.txt".to_string(),
                data: b"This is a text file for testing find command.\n".to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        fs.files.insert(
            "/test_dir/file2.log".to_string(),
            File {
                name: "/test_dir/file2.log".to_string(),
                data: b"Log file for testing.\n".to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        fs.files.insert(
            "/test_dir/subdir/config.conf".to_string(),
            File {
                name: "/test_dir/subdir/config.conf".to_string(),
                data: b"# Configuration file\nsetting1=value1\nsetting2=value2\n".to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        fs.files.insert(
            "/test_dir/subdir/backup.bak".to_string(),
            File {
                name: "/test_dir/subdir/backup.bak".to_string(),
                data: b"Backup file content.\n".to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        // Test file for sed command
        fs.files.insert("/sed_test.txt".to_string(), File {
            name: "/sed_test.txt".to_string(),
            data: b"The quick brown fox jumps over the lazy dog.\nFoo bar baz foo bar baz.\nTest test test.\nReplace me with something else.\nAnother line with foo in it.\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Create test files for Phase 7 commands (tar, cut)

        // Test CSV file for cut command
        fs.files.insert("/data.csv".to_string(), File {
            name: "/data.csv".to_string(),
            data: b"Name,Age,City,Occupation\nJohn,30,New York,Engineer\nJane,25,Los Angeles,Designer\nBob,35,Chicago,Manager\nAlice,28,Houston,Analyst\nCharlie,40,Miami,Developer\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Test tab-separated file for cut command
        fs.files.insert("/data.tsv".to_string(), File {
            name: "/data.tsv".to_string(),
            data: b"ID\tName\tScore\tGrade\n1\tAlice\t95\tA\n2\tBob\t87\tB\n3\tCharlie\t92\tA\n4\tDiana\t78\tC\n5\tEve\t88\tB\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Files to be archived with tar
        fs.files.insert(
            "/doc1.txt".to_string(),
            File {
                name: "/doc1.txt".to_string(),
                data: b"This is document 1.\nIt contains some text for testing tar command.\n"
                    .to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        fs.files.insert(
            "/doc2.txt".to_string(),
            File {
                name: "/doc2.txt".to_string(),
                data: b"This is document 2.\nMore text for the tar archive test.\n".to_vec(),
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        fs.files.insert("/notes.md".to_string(), File {
            name: "/notes.md".to_string(),
            data: b"# Project Notes\n\n## Phase 7\n- Implement tar command\n- Implement cut command\n- Add test files\n- Update kernel test mode\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Test files for awk command
        fs.files.insert("/awk_data.txt".to_string(), File {
            name: "/awk_data.txt".to_string(),
            data: b"Name Age City Occupation\nJohn 30 New_York Engineer\nJane 25 Los_Angeles Designer\nBob 35 Chicago Manager\nAlice 28 Houston Analyst\nCharlie 40 Miami Developer\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        fs.files.insert("/awk_test.csv".to_string(), File {
            name: "/awk_test.csv".to_string(),
            data: b"ID,Name,Score,Grade\n1,Alice,95,A\n2,Bob,87,B\n3,Charlie,92,A\n4,Diana,78,C\n5,Eve,88,B\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        fs.files.insert("/server_log.txt".to_string(), File {
            name: "/server_log.txt".to_string(),
            data: b"2024-01-15 10:30:45 INFO Server started\n2024-01-15 10:31:22 ERROR Connection failed\n2024-01-15 10:32:10 WARN Disk space low\n2024-01-15 10:33:05 INFO User login successful\n2024-01-15 10:34:30 ERROR Database timeout\n2024-01-15 10:35:15 INFO Backup completed\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Test files for Phase 8 commands (head, gzip)

        // Large file for head command testing
        fs.files.insert("/large_file.txt".to_string(), File {
            name: "/large_file.txt".to_string(),
            data: b"Line 1: This is a test file for head command\nLine 2: It contains multiple lines\nLine 3: To demonstrate head functionality\nLine 4: With various line numbers\nLine 5: Showing first N lines\nLine 6: Where N can be specified\nLine 7: Using -n option\nLine 8: Or --lines option\nLine 9: Default is 10 lines\nLine 10: This is line 10\nLine 11: This is line 11\nLine 12: This is line 12\nLine 13: This is line 13\nLine 14: This is line 14\nLine 15: This is line 15\nLine 16: This is line 16\nLine 17: This is line 17\nLine 18: This is line 18\nLine 19: This is line 19\nLine 20: This is line 20\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // File to compress with gzip
        fs.files.insert("/compress_me.txt".to_string(), File {
            name: "/compress_me.txt".to_string(),
            data: b"This is a file that will be compressed with gzip command.\nIt contains some repetitive text for compression testing.\nRepeating patterns help demonstrate compression ratios.\nAAAAA BBBBB CCCCC DDDDD EEEEE FFFFF GGGGG HHHHH IIIII JJJJJ\nAAAAA BBBBB CCCCC DDDDD EEEEE FFFFF GGGGG HHHHH IIIII JJJJJ\nAAAAA BBBBB CCCCC DDDDD EEEEE FFFFF GGGGG HHHHH IIIII JJJJJ\nThe quick brown fox jumps over the lazy dog.\nThe quick brown fox jumps over the lazy dog.\nThe quick brown fox jumps over the lazy dog.\nEnd of file for gzip compression testing.\n".to_vec(),
            mode: S_IFREG | DEFAULT_FILE_MODE,
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });
        timestamp += 1;

        // Already compressed file for gunzip testing
        let mut compressed_data = Vec::new();
        compressed_data.extend_from_slice(b"\x1f\x8b\x08\x00"); // GZIP magic + deflate
        compressed_data.extend_from_slice(b"This is a pre-compressed file.\nIt will be decompressed with gunzip.\nGZIP format simulation for testing.\n");
        compressed_data.extend_from_slice(&(56 as u32).to_le_bytes()); // CRC32 placeholder
        compressed_data.extend_from_slice(&(56 as u32).to_le_bytes()); // Size placeholder

        fs.files.insert(
            "/pre_compressed.txt.gz".to_string(),
            File {
                name: "/pre_compressed.txt.gz".to_string(),
                data: compressed_data,
                mode: S_IFREG | DEFAULT_FILE_MODE,
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
        timestamp += 1;

        // Create user database files
        Self::create_default_user_database_direct(&mut fs, timestamp);
        let _ = timestamp + 1; // Increment for consistency, but we don't use it further

        fs
    }

    /// Create default user database files directly (bypassing permission checks)
    fn create_default_user_database_direct(fs: &mut FileSystem, timestamp: u64) {
        // Create /etc/passwd with default content
        fs.files.insert("/etc/passwd".to_string(), File {
            name: "/etc/passwd".to_string(),
            data: b"root:x:0:0:root:/root:/bin/sh\nuser:x:1000:1000:Regular User:/home/user:/bin/sh\nnobody:x:65534:65534:nobody:/nonexistent:/bin/false\n".to_vec(),
            mode: S_IFREG | 0o644, // rw-r--r--
            uid: ROOT_UID,
            gid: ROOT_GID,
            size: 0,
            created: timestamp,
            modified: timestamp,
            accessed: timestamp,
        });

        // Create /etc/group with default content
        fs.files.insert(
            "/etc/group".to_string(),
            File {
                name: "/etc/group".to_string(),
                data: b"root:x:0:root\nuser:x:1000:user\nusers:x:100:user\nnobody:x:65534:\n"
                    .to_vec(),
                mode: S_IFREG | 0o644, // rw-r--r--
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );

        // Create /etc/shadow file (empty for now)
        fs.files.insert(
            "/etc/shadow".to_string(),
            File {
                name: "/etc/shadow".to_string(),
                data: b"".to_vec(),
                mode: S_IFREG | 0o600, // rw-------
                uid: ROOT_UID,
                gid: ROOT_GID,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );
    }

    /// Create a directory with default permissions (backward compatibility)
    pub fn create_directory(&mut self, path: &str) -> bool {
        use crate::access::current::{current_egid, current_euid};
        self.create_directory_with_metadata(
            path,
            DEFAULT_DIR_MODE,
            current_euid(),
            current_egid(),
            0,
        )
    }

    /// Create a file with content and default permissions (backward compatibility)
    pub fn create_file(&mut self, path: &str, content: &[u8]) -> bool {
        use crate::access::current::{current_egid, current_euid};
        self.create_file_with_metadata(
            path,
            content,
            DEFAULT_FILE_MODE,
            current_euid(),
            current_egid(),
            0,
        )
    }

    /// Create a directory with full metadata
    pub fn create_directory_with_metadata(
        &mut self,
        path: &str,
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> bool {
        let normalized_path = self.normalize_path(path);

        // Check if directory already exists
        if self.files.contains_key(&normalized_path) {
            return false;
        }

        // Special case: root directory "/" has no parent
        if normalized_path == "/" {
            self.files.insert(
                normalized_path.clone(),
                File {
                    name: normalized_path.clone(),
                    data: Vec::new(),
                    mode: S_IFDIR | mode,
                    uid,
                    gid,
                    size: 0,
                    created: timestamp,
                    modified: timestamp,
                    accessed: timestamp,
                },
            );
            return true;
        }

        // Get parent directory
        let parent_path = {
            let last_slash = normalized_path.rfind('/').unwrap_or(0);
            if last_slash == 0 {
                "/".to_string()
            } else {
                normalized_path[..last_slash].to_string()
            }
        };

        // Check parent directory exists and we have write permission
        if let Some(parent_dir) = self.files.get(&parent_path) {
            let context = get_current_context();
            if !crate::access::checker::can_create_file(
                &context,
                parent_dir.uid,
                parent_dir.gid,
                parent_dir.mode,
            ) {
                return false;
            }
        } else {
            // Parent directory doesn't exist
            return false;
        }

        self.files.insert(
            normalized_path.clone(),
            File {
                name: normalized_path.clone(),
                data: Vec::new(),
                mode: S_IFDIR | mode,
                uid,
                gid,
                size: 0,
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );

        true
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
    ) -> bool {
        let normalized_path = self.normalize_path(path);

        // Check if file already exists
        if self.files.contains_key(&normalized_path) {
            return false;
        }

        // Get parent directory
        let parent_path = if normalized_path == "/" {
            // Root file - no parent
            return false;
        } else {
            let last_slash = normalized_path.rfind('/').unwrap_or(0);
            if last_slash == 0 {
                "/".to_string()
            } else {
                normalized_path[..last_slash].to_string()
            }
        };

        // Check parent directory exists and we have write permission
        if let Some(parent_dir) = self.files.get(&parent_path) {
            let context = get_current_context();
            if !crate::access::checker::can_create_file(
                &context,
                parent_dir.uid,
                parent_dir.gid,
                parent_dir.mode,
            ) {
                return false;
            }
        } else {
            // Parent directory doesn't exist
            return false;
        }

        self.files.insert(
            normalized_path.clone(),
            File {
                name: normalized_path.clone(),
                data: content.to_vec(),
                mode: S_IFREG | mode,
                uid,
                gid,
                size: content.len(),
                created: timestamp,
                modified: timestamp,
                accessed: timestamp,
            },
        );

        true
    }

    /// Create default user database files (/etc/passwd and /etc/group)
    fn create_default_user_database(_fs: &mut FileSystem, _timestamp: u64) {
        // This method is kept for backward compatibility
        // The actual initialization is done in create_default_user_database_direct
        // which is called from FileSystem::new()
    }

    /// Write to a file (creates if doesn't exist) with default permissions
    pub fn write_file(&mut self, path: &str, content: &[u8]) -> bool {
        use crate::access::current::{current_egid, current_euid};
        self.write_file_with_metadata(
            path,
            content,
            DEFAULT_FILE_MODE,
            current_euid(),
            current_egid(),
            0,
        )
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
    ) -> bool {
        let normalized_path = self.normalize_path(path);

        if let Some(file) = self.files.get_mut(&normalized_path) {
            // Check if it's a regular file (not directory)
            if (file.mode & S_IFDIR) != 0 {
                return false; // Can't write to a directory
            }

            // Check write permission
            let context = get_current_context();
            if !check_permission(&context, file.uid, file.gid, file.mode, AccessType::Write) {
                return false;
            }

            file.data = content.to_vec();
            file.size = content.len();
            file.modified = timestamp;
            file.accessed = timestamp;
            true
        } else {
            // Create the file if it doesn't exist
            self.create_file_with_metadata(path, content, mode, uid, gid, timestamp);
            true
        }
    }

    /// Read a file
    pub fn read_file(&self, path: &str) -> Option<&File> {
        let normalized_path = self.normalize_path(path);

        // Check if file exists
        let file = self.files.get(&normalized_path)?;

        // Check read permission
        let context = get_current_context();
        if !check_permission(&context, file.uid, file.gid, file.mode, AccessType::Read) {
            return None;
        }

        Some(file)
    }

    /// List directory contents
    pub fn list_directory(&self, path: &str) -> Vec<&File> {
        let normalized_path = self.normalize_path(path);
        let mut result = Vec::new();

        // Special case: root directory
        if normalized_path == "/" {
            for (file_path, file) in &self.files {
                // For root, we want files/directories at top level
                // e.g., "/README.md", "/bin", "/etc" but not "/etc/config.txt"
                if file_path.starts_with("/") && file_path != "/" {
                    // Check if it's a direct child of root (only one component)
                    let remaining = &file_path[1..]; // Skip leading "/"
                    if !remaining.contains('/') {
                        result.push(file);
                    }
                }
            }
        } else {
            // For non-root directories
            let dir_with_slash = if normalized_path.ends_with('/') {
                normalized_path.clone()
            } else {
                format!("{}/", normalized_path)
            };

            for (file_path, file) in &self.files {
                if file_path.starts_with(&dir_with_slash) && file_path != &dir_with_slash {
                    // Get the part after the directory path
                    let remaining = &file_path[dir_with_slash.len()..];
                    // Only include direct children (no further slashes)
                    if !remaining.contains('/') {
                        result.push(file);
                    }
                }
            }
        }

        result
    }

    /// Check if path exists
    pub fn exists(&self, path: &str) -> bool {
        let normalized_path = self.normalize_path(path);
        self.files.contains_key(&normalized_path)
    }

    /// Check if path is a directory
    pub fn is_directory(&self, path: &str) -> bool {
        let normalized_path = self.normalize_path(path);
        self.files
            .get(&normalized_path)
            .map_or(false, |f| (f.mode & S_IFDIR) != 0)
    }

    /// Check if path is a regular file
    pub fn is_regular_file(&self, path: &str) -> bool {
        let normalized_path = self.normalize_path(path);
        self.files
            .get(&normalized_path)
            .map_or(false, |f| (f.mode & S_IFREG) != 0)
    }

    /// Get total size of all files in filesystem
    pub fn total_size(&self) -> usize {
        self.files.values().map(|f| f.size).sum()
    }

    /// Get total number of files in filesystem (for inode count)
    pub fn files_count(&self) -> usize {
        self.files.len()
    }

    /// Get file mode (permissions)
    pub fn get_file_mode(&self, path: &str) -> Option<Mode> {
        let normalized_path = self.normalize_path(path);
        self.files.get(&normalized_path).map(|f| f.mode)
    }

    /// Set file mode (permissions)
    pub fn set_file_mode(&mut self, path: &str, mode: Mode) -> Result<(), String> {
        let normalized_path = self.normalize_path(path);

        if let Some(file) = self.files.get_mut(&normalized_path) {
            // Check permission: need to be file owner or root
            let context = get_current_context();
            if context.euid != file.uid && !context.is_root() {
                return Err("Permission denied: not file owner".to_string());
            }

            // Preserve file type bits, only change permission bits
            let file_type = file.mode & S_IFDIR; // Keep directory bit if set
            file.mode = file_type | (mode & 0o7777); // Keep only permission bits
            Ok(())
        } else {
            Err(format!("File not found: {}", path))
        }
    }

    /// Get file owner (UID, GID)
    pub fn get_file_owner(&self, path: &str) -> Option<(Uid, Gid)> {
        let normalized_path = self.normalize_path(path);
        self.files.get(&normalized_path).map(|f| (f.uid, f.gid))
    }

    /// Set file owner (UID, GID)
    pub fn set_file_owner(&mut self, path: &str, uid: Uid, gid: Gid) -> Result<(), String> {
        let normalized_path = self.normalize_path(path);

        if let Some(file) = self.files.get_mut(&normalized_path) {
            // Check permission: need to be root
            let context = get_current_context();
            if !context.is_root() {
                return Err("Permission denied: must be root".to_string());
            }

            file.uid = uid;
            file.gid = gid;
            Ok(())
        } else {
            Err(format!("File not found: {}", path))
        }
    }

    /// Get file size
    pub fn get_file_size(&self, path: &str) -> Option<usize> {
        let normalized_path = self.normalize_path(path);
        self.files.get(&normalized_path).map(|f| f.size)
    }

    /// Update file access time
    pub fn update_access_time(&mut self, path: &str, timestamp: u64) -> Result<(), String> {
        let normalized_path = self.normalize_path(path);

        if let Some(file) = self.files.get_mut(&normalized_path) {
            file.accessed = timestamp;
            Ok(())
        } else {
            Err(format!("File not found: {}", path))
        }
    }

    /// Update file modification time
    pub fn update_modification_time(&mut self, path: &str, timestamp: u64) -> Result<(), String> {
        let normalized_path = self.normalize_path(path);

        if let Some(file) = self.files.get_mut(&normalized_path) {
            file.modified = timestamp;
            Ok(())
        } else {
            Err(format!("File not found: {}", path))
        }
    }

    /// Delete a file or directory
    pub fn delete(&mut self, path: &str) -> bool {
        let normalized_path = self.normalize_path(path);

        // Check if it exists
        let file = match self.files.get(&normalized_path) {
            Some(f) => f,
            None => return false,
        };

        // Get parent directory
        let parent_path = if normalized_path == "/" {
            // Root directory has no parent
            return false; // Can't delete root
        } else {
            let last_slash = normalized_path.rfind('/').unwrap_or(0);
            if last_slash == 0 {
                "/".to_string()
            } else {
                normalized_path[..last_slash].to_string()
            }
        };

        // Get parent directory info
        let parent_dir = match self.files.get(&parent_path) {
            Some(d) => d,
            None => return false, // Parent doesn't exist
        };

        // Check delete permission using checker module
        let context = get_current_context();
        if !crate::access::checker::can_delete_file(
            &context,
            parent_dir.uid,
            parent_dir.gid,
            parent_dir.mode,
            file.uid,
        ) {
            return false;
        }

        // Remove the file/directory
        self.files.remove(&normalized_path);

        // Also remove any files inside if it was a directory
        if normalized_path != "/" {
            let prefix = if normalized_path.ends_with('/') {
                normalized_path.clone()
            } else {
                format!("{}/", normalized_path)
            };

            let keys_to_remove: Vec<String> = self
                .files
                .keys()
                .filter(|k| k.starts_with(&prefix))
                .cloned()
                .collect();

            for key in keys_to_remove {
                self.files.remove(&key);
            }
        }

        true
    }

    /// Normalize a path (remove trailing slashes, handle . and ..)
    pub fn normalize_path(&self, path: &str) -> String {
        let mut parts: Vec<&str> = path.split('/').filter(|&p| !p.is_empty()).collect();

        // Handle . and ..
        let mut i = 0;
        while i < parts.len() {
            if parts[i] == "." {
                parts.remove(i);
            } else if parts[i] == ".." {
                if i > 0 {
                    parts.remove(i - 1);
                    parts.remove(i - 1);
                    i -= 1;
                } else {
                    // .. at the beginning - remove it
                    parts.remove(i);
                }
            } else {
                i += 1;
            }
        }

        if parts.is_empty() {
            String::from("/")
        } else {
            format!("/{}", parts.join("/"))
        }
    }
}

impl FileSystemTrait for FileSystem {
    fn create_directory(&mut self, path: &str) -> bool {
        FileSystem::create_directory(self, path)
    }

    fn create_file(&mut self, path: &str, content: &[u8]) -> bool {
        FileSystem::create_file(self, path, content)
    }

    fn create_directory_with_metadata(
        &mut self,
        path: &str,
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> bool {
        FileSystem::create_directory_with_metadata(self, path, mode, uid, gid, timestamp)
    }

    fn create_file_with_metadata(
        &mut self,
        path: &str,
        content: &[u8],
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> bool {
        FileSystem::create_file_with_metadata(self, path, content, mode, uid, gid, timestamp)
    }

    fn write_file(&mut self, path: &str, content: &[u8]) -> bool {
        FileSystem::write_file(self, path, content)
    }

    fn write_file_with_metadata(
        &mut self,
        path: &str,
        content: &[u8],
        mode: Mode,
        uid: Uid,
        gid: Gid,
        timestamp: u64,
    ) -> bool {
        FileSystem::write_file_with_metadata(self, path, content, mode, uid, gid, timestamp)
    }

    fn read_file(&mut self, path: &str) -> Option<&File> {
        FileSystem::read_file(self, path)
    }

    fn list_directory(&mut self, path: &str) -> Vec<&File> {
        FileSystem::list_directory(self, path)
    }

    fn exists(&self, path: &str) -> bool {
        FileSystem::exists(self, path)
    }

    fn is_directory(&self, path: &str) -> bool {
        FileSystem::is_directory(self, path)
    }

    fn is_regular_file(&self, path: &str) -> bool {
        FileSystem::is_regular_file(self, path)
    }

    fn total_size(&self) -> usize {
        FileSystem::total_size(self)
    }

    fn files_count(&self) -> usize {
        FileSystem::files_count(self)
    }

    fn get_file_mode(&self, path: &str) -> Option<Mode> {
        FileSystem::get_file_mode(self, path)
    }

    fn set_file_mode(&mut self, path: &str, mode: Mode) -> Result<(), String> {
        FileSystem::set_file_mode(self, path, mode)
    }

    fn get_file_owner(&self, path: &str) -> Option<(Uid, Gid)> {
        FileSystem::get_file_owner(self, path)
    }

    fn set_file_owner(&mut self, path: &str, uid: Uid, gid: Gid) -> Result<(), String> {
        FileSystem::set_file_owner(self, path, uid, gid)
    }

    fn get_file_size(&self, path: &str) -> Option<usize> {
        FileSystem::get_file_size(self, path)
    }

    fn update_access_time(&mut self, path: &str, timestamp: u64) -> Result<(), String> {
        FileSystem::update_access_time(self, path, timestamp)
    }

    fn update_modification_time(&mut self, path: &str, timestamp: u64) -> Result<(), String> {
        FileSystem::update_modification_time(self, path, timestamp)
    }

    fn delete(&mut self, path: &str) -> bool {
        FileSystem::delete(self, path)
    }

    fn normalize_path(&self, path: &str) -> String {
        FileSystem::normalize_path(self, path)
    }
}

// FileSystem is Send since all its fields are Send
unsafe impl Send for FileSystem {}

lazy_static! {
    /// Global filesystem instance
    ///
    /// By default, uses BTRFS filesystem. To switch back to in-memory filesystem,
    /// change the type to `Mutex<FileSystem>` instead of `Mutex<Box<dyn FileSystemTrait + Send>>`
    pub static ref FS: Mutex<Box<dyn FileSystemTrait + Send>> = Mutex::new(Box::new({
        #[cfg(feature = "btrfs")]
        {
            use crate::fs::btrfs::BtrfsFileSystem;
            let mut fs = BtrfsFileSystem::new();
            // Initialize default filesystem structure
            if let Err(e) = fs.create_default_filesystem() {
                log::error!("Failed to create BTRFS default filesystem: {}", e);
            }
            fs
        }
        #[cfg(not(feature = "btrfs"))]
        {
            FileSystem::new()
        }
    }));
}

/// Initialize filesystem
pub fn init() {
    // Filesystem is already initialized by lazy_static
}
