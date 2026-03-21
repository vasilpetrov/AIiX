//! Process context for access control
//!
//! Tracks the current user's identity and permissions for access control decisions.

use crate::access::types::{Gid, Mode, Uid, DEFAULT_UMASK, ROOT_GID, ROOT_UID};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

/// Process context for access control decisions
#[derive(Debug, Clone)]
pub struct ProcessContext {
    /// Process ID
    pub pid: u64,
    /// Real user ID (who started the process)
    pub uid: Uid,
    /// Effective user ID (used for permission checks)
    pub euid: Uid,
    /// Real group ID
    pub gid: Gid,
    /// Effective group ID
    pub egid: Gid,
    /// Supplementary group IDs
    pub supplementary_gids: Vec<Gid>,
    /// Default permission mask (umask)
    pub umask: Mode,
}

impl ProcessContext {
    /// Create a new root process context (UID 0)
    pub fn new_root() -> Self {
        Self {
            pid: 1, // Typically PID 1 is init/root process
            uid: ROOT_UID,
            euid: ROOT_UID,
            gid: ROOT_GID,
            egid: ROOT_GID,
            supplementary_gids: vec![ROOT_GID],
            umask: DEFAULT_UMASK,
        }
    }

    /// Create a new user process context
    pub fn new_user(uid: Uid, gid: Gid) -> Self {
        Self {
            pid: 0, // Will be set by process manager
            uid,
            euid: uid,
            gid,
            egid: gid,
            supplementary_gids: vec![gid],
            umask: DEFAULT_UMASK,
        }
    }

    /// Check if process is running as root (effective UID 0)
    pub fn is_root(&self) -> bool {
        self.euid == ROOT_UID
    }

    /// Check if process is in the specified group
    pub fn in_group(&self, gid: Gid) -> bool {
        self.egid == gid || self.supplementary_gids.contains(&gid)
    }

    /// Set effective user ID (requires privileges)
    pub fn set_euid(&mut self, euid: Uid) -> Result<(), String> {
        // In real system, this would check privileges
        // For now, allow root to set any, users can only set to their own UID
        if self.is_root() || euid == self.uid {
            self.euid = euid;
            Ok(())
        } else {
            Err("Permission denied: cannot set effective UID".to_string())
        }
    }

    /// Set effective group ID (requires privileges)
    pub fn set_egid(&mut self, egid: Gid) -> Result<(), String> {
        // Similar logic to set_euid
        if self.is_root() || self.in_group(egid) {
            self.egid = egid;
            Ok(())
        } else {
            Err("Permission denied: cannot set effective GID".to_string())
        }
    }

    /// Set umask (default permission mask)
    pub fn set_umask(&mut self, umask: Mode) {
        // Only keep permission bits (0o777)
        self.umask = umask & 0o777;
    }

    /// Get current umask as octal string
    pub fn umask_string(&self) -> String {
        format!("{:04o}", self.umask)
    }

    /// Check if process can access file based on permissions
    /// This is a simplified check - full implementation will be in AccessChecker
    pub fn can_access_file(
        &self,
        file_uid: Uid,
        file_gid: Gid,
        file_mode: Mode,
        need_write: bool,
    ) -> bool {
        // Root can do almost anything
        if self.is_root() {
            return true;
        }

        // Check owner permissions
        if self.euid == file_uid {
            if need_write {
                return (file_mode & 0o200) != 0; // Owner write bit
            } else {
                return (file_mode & 0o400) != 0; // Owner read bit
            }
        }

        // Check group permissions
        if self.in_group(file_gid) {
            if need_write {
                return (file_mode & 0o020) != 0; // Group write bit
            } else {
                return (file_mode & 0o040) != 0; // Group read bit
            }
        }

        // Check others permissions
        if need_write {
            (file_mode & 0o002) != 0 // Others write bit
        } else {
            (file_mode & 0o004) != 0 // Others read bit
        }
    }

    /// Check if process can become the specified user (for setuid)
    pub fn can_become_user(&self, target_uid: Uid) -> bool {
        // Root can become any user
        if self.is_root() {
            return true;
        }

        // Regular users can only become themselves
        self.euid == target_uid
    }

    /// Check if process can become the specified group (for setgid)
    pub fn can_become_group(&self, target_gid: Gid) -> bool {
        // Root can become any group
        if self.is_root() {
            return true;
        }

        // Users can become groups they're in
        self.in_group(target_gid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_root_context() {
        let ctx = ProcessContext::new_root();
        assert!(ctx.is_root());
        assert_eq!(ctx.uid, ROOT_UID);
        assert_eq!(ctx.euid, ROOT_UID);
        assert_eq!(ctx.umask, DEFAULT_UMASK);
    }

    #[test]
    fn test_user_context() {
        let ctx = ProcessContext::new_user(1000, 1000);
        assert!(!ctx.is_root());
        assert_eq!(ctx.uid, 1000);
        assert_eq!(ctx.euid, 1000);
        assert!(ctx.in_group(1000));
    }

    #[test]
    fn test_permission_check() {
        let root = ProcessContext::new_root();
        let user = ProcessContext::new_user(1000, 1000);

        // Root can always access
        assert!(root.can_access_file(2000, 2000, 0o600, true));
        assert!(root.can_access_file(2000, 2000, 0o600, false));

        // User can access their own files with appropriate permissions
        assert!(user.can_access_file(1000, 1000, 0o600, true)); // Owner write
        assert!(user.can_access_file(1000, 1000, 0o400, false)); // Owner read
        assert!(!user.can_access_file(1000, 1000, 0o400, true)); // No owner write

        // User cannot access others' files without permission
        assert!(!user.can_access_file(2000, 2000, 0o600, true));
        assert!(!user.can_access_file(2000, 2000, 0o600, false));

        // User can access with group permissions
        let mut user_in_group = ProcessContext::new_user(1000, 1000);
        user_in_group.supplementary_gids.push(2000);
        assert!(user_in_group.can_access_file(3000, 2000, 0o060, true)); // Group write
        assert!(user_in_group.can_access_file(3000, 2000, 0o040, false)); // Group read

        // User can access with others permissions
        assert!(user.can_access_file(2000, 2000, 0o002, true)); // Others write
        assert!(user.can_access_file(2000, 2000, 0o004, false)); // Others read
    }

    #[test]
    fn test_umask() {
        let mut ctx = ProcessContext::new_root();
        assert_eq!(ctx.umask, DEFAULT_UMASK);

        ctx.set_umask(0o027);
        assert_eq!(ctx.umask, 0o027);
        assert_eq!(ctx.umask_string(), "0027");

        // Test that only permission bits are kept
        ctx.set_umask(0o4777);
        assert_eq!(ctx.umask, 0o777); // Only last 9 bits
    }
}
