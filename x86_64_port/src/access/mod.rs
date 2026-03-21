//! Access control module for AIiX
//!
//! This module implements POSIX-style access control including:
//! - User and group management (UID/GID)
//! - File permissions (read/write/execute for owner/group/others)
//! - Permission checking and enforcement
//! - User context tracking

pub mod types;
pub use types::{Gid, Mode, Uid, NOBODY_GID, NOBODY_UID, ROOT_GID, ROOT_UID};

// Re-export commonly used constants
pub use types::{
    DEFAULT_DIR_MODE, DEFAULT_FILE_MODE, DEFAULT_UMASK, S_IFBLK, S_IFCHR, S_IFDIR, S_IFIFO,
    S_IFLNK, S_IFMT, S_IFREG, S_IFSOCK, S_IRGRP, S_IROTH, S_IRUSR, S_IRWXG, S_IRWXO, S_IRWXU,
    S_ISGID, S_ISUID, S_ISVTX, S_IWGRP, S_IWOTH, S_IWUSR, S_IXGRP, S_IXOTH, S_IXUSR,
};

// Re-export helper functions
pub use types::{
    apply_umask, default_dir_mode_with_umask, default_file_mode_with_umask, is_directory,
    is_regular_file, mode_to_string, parse_octal_mode,
};

// Other submodules will be added as we implement them
pub mod checker;
pub mod context;
pub mod current;
pub mod database;
pub mod user;
// pub mod commands;

// Re-export commonly used items
pub use context::ProcessContext;
pub use database::UserDatabase;
pub use user::{Group, User};
