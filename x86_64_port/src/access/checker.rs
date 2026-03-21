//! POSIX permission checking and enforcement
//!
//! This module provides functions for checking file access permissions
//! according to POSIX standards, including special bits (setuid, setgid, sticky).

use crate::access::context::ProcessContext;
use crate::access::types::{Gid, Mode, Uid};

/// Check if a process can access a file with the given permissions
///
/// # Arguments
/// * `context` - The process context (current user/group)
/// * `file_uid` - File owner's UID
/// * `file_gid` - File owner's GID
/// * `file_mode` - File mode (including type and permission bits)
/// * `access_type` - Type of access requested (read, write, execute)
///
/// # Returns
/// `true` if access is allowed, `false` otherwise
pub fn check_permission(
    context: &ProcessContext,
    file_uid: Uid,
    file_gid: Gid,
    file_mode: Mode,
    access_type: AccessType,
) -> bool {
    // Root user (UID 0) can access everything except write access to
    // read-only filesystems (which we don't have yet)
    if context.is_root() {
        return true;
    }

    // Check based on user/group membership
    if context.uid == file_uid {
        // Check owner permissions
        check_owner_permission(file_mode, access_type)
    } else if context.in_group(file_gid) {
        // Check group permissions
        check_group_permission(file_mode, access_type)
    } else {
        // Check other permissions
        check_other_permission(file_mode, access_type)
    }
}

/// Type of file access being requested
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessType {
    /// Read access (S_IRUSR, S_IRGRP, S_IROTH)
    Read,
    /// Write access (S_IWUSR, S_IWGRP, S_IWOTH)
    Write,
    /// Execute access (S_IXUSR, S_IXGRP, S_IXOTH)
    Execute,
}

/// Check owner permissions for the given access type
fn check_owner_permission(file_mode: Mode, access_type: AccessType) -> bool {
    match access_type {
        AccessType::Read => (file_mode & 0o0400) != 0, // S_IRUSR
        AccessType::Write => (file_mode & 0o0200) != 0, // S_IWUSR
        AccessType::Execute => (file_mode & 0o0100) != 0, // S_IXUSR
    }
}

/// Check group permissions for the given access type
fn check_group_permission(file_mode: Mode, access_type: AccessType) -> bool {
    match access_type {
        AccessType::Read => (file_mode & 0o0040) != 0, // S_IRGRP
        AccessType::Write => (file_mode & 0o0020) != 0, // S_IWGRP
        AccessType::Execute => (file_mode & 0o0010) != 0, // S_IXGRP
    }
}

/// Check other permissions for the given access type
fn check_other_permission(file_mode: Mode, access_type: AccessType) -> bool {
    match access_type {
        AccessType::Read => (file_mode & 0o0004) != 0, // S_IROTH
        AccessType::Write => (file_mode & 0o0002) != 0, // S_IWOTH
        AccessType::Execute => (file_mode & 0o0001) != 0, // S_IXOTH
    }
}

/// Check if a file has the setuid bit set
pub fn is_setuid(file_mode: Mode) -> bool {
    (file_mode & 0o4000) != 0 // S_ISUID
}

/// Check if a file has the setgid bit set
pub fn is_setgid(file_mode: Mode) -> bool {
    (file_mode & 0o2000) != 0 // S_ISGID
}

/// Check if a file/directory has the sticky bit set
pub fn is_sticky(file_mode: Mode) -> bool {
    (file_mode & 0o1000) != 0 // S_ISVTX
}

/// Check if effective UID should be changed for setuid executables
pub fn get_effective_uid(context: &ProcessContext, file_uid: Uid, file_mode: Mode) -> Uid {
    if is_setuid(file_mode) && context.can_become_user(file_uid) {
        file_uid
    } else {
        context.euid
    }
}

/// Check if effective GID should be changed for setgid executables
pub fn get_effective_gid(context: &ProcessContext, file_gid: Gid, file_mode: Mode) -> Gid {
    if is_setgid(file_mode) && context.can_become_group(file_gid) {
        file_gid
    } else {
        context.egid
    }
}

/// Check directory traversal permissions
///
/// To traverse a directory (access files within it), a process needs
/// execute permission on the directory.
pub fn can_traverse_directory(
    context: &ProcessContext,
    dir_uid: Uid,
    dir_gid: Gid,
    dir_mode: Mode,
) -> bool {
    check_permission(context, dir_uid, dir_gid, dir_mode, AccessType::Execute)
}

/// Check if a file can be deleted from a directory
///
/// For non-sticky directories: need write permission on the directory
/// For sticky directories: need to be owner of the file or directory
pub fn can_delete_file(
    context: &ProcessContext,
    dir_uid: Uid,
    dir_gid: Gid,
    dir_mode: Mode,
    file_uid: Uid,
) -> bool {
    // First check if we have write permission on the directory
    if !check_permission(context, dir_uid, dir_gid, dir_mode, AccessType::Write) {
        return false;
    }

    // If directory has sticky bit, check additional restrictions
    if is_sticky(dir_mode) {
        // In sticky directories, only the file owner or directory owner can delete
        context.uid == file_uid || context.uid == dir_uid
    } else {
        true
    }
}

/// Check if a file can be created in a directory
///
/// Need write permission on the directory
pub fn can_create_file(
    context: &ProcessContext,
    dir_uid: Uid,
    dir_gid: Gid,
    dir_mode: Mode,
) -> bool {
    check_permission(context, dir_uid, dir_gid, dir_mode, AccessType::Write)
}

/// Check if a file can be renamed within a directory
///
/// Need write permission on both source and destination directories
pub fn can_rename_file(
    context: &ProcessContext,
    src_dir_uid: Uid,
    src_dir_gid: Gid,
    src_dir_mode: Mode,
    dst_dir_uid: Uid,
    dst_dir_gid: Gid,
    dst_dir_mode: Mode,
) -> bool {
    check_permission(
        context,
        src_dir_uid,
        src_dir_gid,
        src_dir_mode,
        AccessType::Write,
    ) && check_permission(
        context,
        dst_dir_uid,
        dst_dir_gid,
        dst_dir_mode,
        AccessType::Write,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::context::ProcessContext;

    #[test]
    fn test_root_can_access_anything() {
        let root_context = ProcessContext::new_root();
        let user_context = ProcessContext::new_user(1000, 1000);

        // Root should be able to access any file
        assert!(check_permission(
            &root_context,
            1000,
            1000,
            0o0000,
            AccessType::Read
        ));
        assert!(check_permission(
            &root_context,
            1000,
            1000,
            0o0000,
            AccessType::Write
        ));
        assert!(check_permission(
            &root_context,
            1000,
            1000,
            0o0000,
            AccessType::Execute
        ));

        // Regular user should not be able to access file with no permissions
        assert!(!check_permission(
            &user_context,
            1000,
            1000,
            0o0000,
            AccessType::Read
        ));
    }

    #[test]
    fn test_owner_permissions() {
        let owner_context = ProcessContext::new_user(1000, 1000);
        let other_context = ProcessContext::new_user(2000, 2000);

        // File with owner read permission
        assert!(check_permission(
            &owner_context,
            1000,
            1000,
            0o0400,
            AccessType::Read
        ));
        assert!(!check_permission(
            &owner_context,
            1000,
            1000,
            0o0400,
            AccessType::Write
        ));
        assert!(!check_permission(
            &owner_context,
            1000,
            1000,
            0o0400,
            AccessType::Execute
        ));

        // Other user should not have access
        assert!(!check_permission(
            &other_context,
            1000,
            1000,
            0o0400,
            AccessType::Read
        ));
    }

    #[test]
    fn test_group_permissions() {
        let mut group_member = ProcessContext::new_user(1000, 1000);
        group_member.supplementary_groups = vec![2000]; // Member of group 2000
        let non_member = ProcessContext::new_user(3000, 3000);

        // File with group read permission
        assert!(check_permission(
            &group_member,
            5000,
            2000,
            0o0040,
            AccessType::Read
        ));
        assert!(!check_permission(
            &non_member,
            5000,
            2000,
            0o0040,
            AccessType::Read
        ));
    }

    #[test]
    fn test_other_permissions() {
        let any_context = ProcessContext::new_user(1000, 1000);

        // File with other read permission
        assert!(check_permission(
            &any_context,
            5000,
            5000,
            0o0004,
            AccessType::Read
        ));
        assert!(!check_permission(
            &any_context,
            5000,
            5000,
            0o0004,
            AccessType::Write
        ));
    }

    #[test]
    fn test_special_bits() {
        let context = ProcessContext::new_user(1000, 1000);

        // Test setuid bit
        assert!(is_setuid(0o4755));
        assert!(!is_setuid(0o0755));

        // Test setgid bit
        assert!(is_setgid(0o2755));
        assert!(!is_setgid(0o0755));

        // Test sticky bit
        assert!(is_sticky(0o1755));
        assert!(!is_sticky(0o0755));
    }

    #[test]
    fn test_directory_traversal() {
        let context = ProcessContext::new_user(1000, 1000);

        // Directory with execute permission
        assert!(can_traverse_directory(&context, 1000, 1000, 0o0100));

        // Directory without execute permission
        assert!(!can_traverse_directory(&context, 1000, 1000, 0o0600));
    }

    #[test]
    fn test_file_deletion() {
        let file_owner = ProcessContext::new_user(1000, 1000);
        let dir_owner = ProcessContext::new_user(2000, 2000);
        let other_user = ProcessContext::new_user(3000, 3000);

        // Non-sticky directory with write permission
        assert!(can_delete_file(&file_owner, 2000, 2000, 0o0222, 1000));

        // Sticky directory - file owner can delete
        assert!(can_delete_file(&file_owner, 2000, 2000, 0o1222, 1000));

        // Sticky directory - directory owner can delete
        assert!(can_delete_file(&dir_owner, 2000, 2000, 0o1222, 1000));

        // Sticky directory - other user cannot delete
        assert!(!can_delete_file(&other_user, 2000, 2000, 0o1222, 1000));
    }
}
