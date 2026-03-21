//! Access control types and constants
//!
//! This module defines the types and constants for POSIX-style access control
//! in AIiX, matching Linux conventions.

use alloc::format;
use alloc::string::String;

/// User ID type (32-bit like Linux)
pub type Uid = u32;

/// Group ID type (32-bit like Linux)
pub type Gid = u32;

/// File mode/permission type (16-bit like Linux)
pub type Mode = u16;

// Special UID/GID values
pub const ROOT_UID: Uid = 0;
pub const ROOT_GID: Gid = 0;
pub const NOBODY_UID: Uid = 65534;
pub const NOBODY_GID: Gid = 65534;

// File type bits (not all implemented yet)
pub const S_IFMT: Mode = 0o170000; // File type mask
pub const S_IFREG: Mode = 0o100000; // Regular file
pub const S_IFDIR: Mode = 0o040000; // Directory
pub const S_IFCHR: Mode = 0o020000; // Character device
pub const S_IFBLK: Mode = 0o060000; // Block device
pub const S_IFIFO: Mode = 0o010000; // FIFO/pipe
pub const S_IFLNK: Mode = 0o120000; // Symbolic link
pub const S_IFSOCK: Mode = 0o140000; // Socket

// Special mode bits
pub const S_ISUID: Mode = 0o4000; // set-user-ID bit
pub const S_ISGID: Mode = 0o2000; // set-group-ID bit
pub const S_ISVTX: Mode = 0o1000; // sticky bit

// Owner permissions
pub const S_IRWXU: Mode = 0o0700; // owner: read, write, execute
pub const S_IRUSR: Mode = 0o0400; // owner: read
pub const S_IWUSR: Mode = 0o0200; // owner: write
pub const S_IXUSR: Mode = 0o0100; // owner: execute

// Group permissions
pub const S_IRWXG: Mode = 0o0070; // group: read, write, execute
pub const S_IRGRP: Mode = 0o0040; // group: read
pub const S_IWGRP: Mode = 0o0020; // group: write
pub const S_IXGRP: Mode = 0o0010; // group: execute

// Others permissions
pub const S_IRWXO: Mode = 0o0007; // others: read, write, execute
pub const S_IROTH: Mode = 0o0004; // others: read
pub const S_IWOTH: Mode = 0o0002; // others: write
pub const S_IXOTH: Mode = 0o0001; // others: execute

// Default permissions
pub const DEFAULT_FILE_MODE: Mode = 0o644; // rw-r--r--
pub const DEFAULT_DIR_MODE: Mode = 0o755; // rwxr-xr-x
pub const DEFAULT_UMASK: Mode = 0o022; // Remove write for group/others

/// Check if mode represents a regular file
pub fn is_regular_file(mode: Mode) -> bool {
    (mode & S_IFMT) == S_IFREG
}

/// Check if mode represents a directory
pub fn is_directory(mode: Mode) -> bool {
    (mode & S_IFMT) == S_IFDIR
}

/// Convert mode to string representation (like ls -l)
pub fn mode_to_string(mode: Mode) -> String {
    let mut s = String::with_capacity(10);

    // File type
    s.push(if is_directory(mode) { 'd' } else { '-' });

    // Owner permissions
    s.push(if mode & S_IRUSR != 0 { 'r' } else { '-' });
    s.push(if mode & S_IWUSR != 0 { 'w' } else { '-' });
    s.push(if mode & S_IXUSR != 0 { 'x' } else { '-' });

    // Group permissions
    s.push(if mode & S_IRGRP != 0 { 'r' } else { '-' });
    s.push(if mode & S_IWGRP != 0 { 'w' } else { '-' });
    s.push(if mode & S_IXGRP != 0 { 'x' } else { '-' });

    // Others permissions
    s.push(if mode & S_IROTH != 0 { 'r' } else { '-' });
    s.push(if mode & S_IWOTH != 0 { 'w' } else { '-' });
    s.push(if mode & S_IXOTH != 0 { 'x' } else { '-' });

    s
}

/// Parse octal mode string (e.g., "755", "644")
pub fn parse_octal_mode(s: &str) -> Result<Mode, String> {
    u16::from_str_radix(s, 8).map_err(|e| format!("Invalid octal mode '{}': {}", s, e))
}

/// Apply umask to mode
pub fn apply_umask(mode: Mode, umask: Mode) -> Mode {
    mode & !umask
}

/// Get default file mode with umask applied
pub fn default_file_mode_with_umask(umask: Mode) -> Mode {
    apply_umask(DEFAULT_FILE_MODE, umask)
}

/// Get default directory mode with umask applied
pub fn default_dir_mode_with_umask(umask: Mode) -> Mode {
    apply_umask(DEFAULT_DIR_MODE, umask)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode_to_string() {
        assert_eq!(mode_to_string(0o755), "-rwxr-xr-x");
        assert_eq!(mode_to_string(0o644), "-rw-r--r--");
        assert_eq!(mode_to_string(0o700), "-rwx------");
        assert_eq!(mode_to_string(S_IFDIR | 0o755), "drwxr-xr-x");
    }

    #[test]
    fn test_parse_octal_mode() {
        assert_eq!(parse_octal_mode("755").unwrap(), 0o755);
        assert_eq!(parse_octal_mode("644").unwrap(), 0o644);
        assert_eq!(parse_octal_mode("0").unwrap(), 0);
        assert!(parse_octal_mode("999").is_err()); // Invalid octal
        assert!(parse_octal_mode("abc").is_err()); // Not octal
    }

    #[test]
    fn test_apply_umask() {
        assert_eq!(apply_umask(0o777, 0o022), 0o755);
        assert_eq!(apply_umask(0o777, 0o027), 0o750);
        assert_eq!(apply_umask(0o666, 0o022), 0o644);
    }

    #[test]
    fn test_file_type_checks() {
        assert!(is_regular_file(S_IFREG | 0o644));
        assert!(!is_regular_file(S_IFDIR | 0o755));
        assert!(is_directory(S_IFDIR | 0o755));
        assert!(!is_directory(S_IFREG | 0o644));
    }
}
