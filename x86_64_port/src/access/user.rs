//! User and group management structures
//!
//! This module defines the User and Group structs for managing user accounts
//! and groups in the system, with serialization to/from /etc/passwd and /etc/group
//! file formats.

use crate::access::types::{Gid, Uid};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

/// User account information
#[derive(Debug, Clone)]
pub struct User {
    /// Username
    pub name: String,
    /// User ID
    pub uid: Uid,
    /// Primary group ID
    pub gid: Gid,
    /// Home directory
    pub home: String,
    /// Default shell
    pub shell: String,
    /// User information (GECOS field: full name, room number, etc.)
    pub gecos: String,
    /// Password (plaintext for now, will be hashed later)
    pub password: String,
    /// Supplementary group IDs
    pub groups: Vec<Gid>,
}

impl User {
    /// Create a new root user (UID 0)
    pub fn new_root() -> Self {
        Self {
            name: "root".to_string(),
            uid: 0,
            gid: 0,
            home: "/root".to_string(),
            shell: "/bin/aish".to_string(),
            gecos: "root".to_string(),
            password: "x".to_string(), // 'x' indicates password in shadow file
            groups: vec![0],           // Root group
        }
    }

    /// Create a new nobody user (UID 65534)
    pub fn new_nobody() -> Self {
        Self {
            name: "nobody".to_string(),
            uid: 65534,
            gid: 65534,
            home: "/".to_string(),
            shell: "/bin/nologin".to_string(),
            gecos: "nobody".to_string(),
            password: "x".to_string(),
            groups: vec![65534], // Nobody group
        }
    }

    /// Create a new regular user
    pub fn new_user(name: String, uid: Uid, gid: Gid) -> Self {
        Self {
            name: name.clone(),
            uid,
            gid,
            home: format!("/home/{}", name),
            shell: "/bin/aish".to_string(),
            gecos: "".to_string(),
            password: "x".to_string(),
            groups: vec![gid], // Primary group
        }
    }

    /// Convert user to /etc/passwd format entry
    /// Format: username:password:UID:GID:GECOS:home:shell
    pub fn to_passwd_entry(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}:{}:{}",
            self.name, self.password, self.uid, self.gid, self.gecos, self.home, self.shell
        )
    }

    /// Parse user from /etc/passwd format entry
    pub fn from_passwd_entry(entry: &str) -> Result<Self, String> {
        let parts: Vec<&str> = entry.split(':').collect();

        if parts.len() < 7 {
            return Err(format!(
                "Invalid passwd entry: expected 7 fields, got {}",
                parts.len()
            ));
        }

        let uid = parts[2]
            .parse::<Uid>()
            .map_err(|e| format!("Invalid UID '{}': {}", parts[2], e))?;

        let gid = parts[3]
            .parse::<Gid>()
            .map_err(|e| format!("Invalid GID '{}': {}", parts[3], e))?;

        Ok(Self {
            name: parts[0].to_string(),
            password: parts[1].to_string(),
            uid,
            gid,
            gecos: parts[4].to_string(),
            home: parts[5].to_string(),
            shell: parts[6].to_string(),
            groups: vec![gid], // Default to primary group only
        })
    }

    /// Check if password matches (plaintext comparison for now)
    pub fn check_password(&self, password: &str) -> bool {
        // For now, simple comparison
        // 'x' means password is in shadow file (not implemented yet)
        if self.password == "x" {
            // In real system, would check /etc/shadow
            // For now, allow any password if marked with 'x'
            true
        } else {
            self.password == password
        }
    }

    /// Set password (plaintext for now)
    pub fn set_password(&mut self, password: &str) {
        self.password = password.to_string();
    }

    /// Add user to supplementary group
    pub fn add_to_group(&mut self, gid: Gid) {
        if !self.groups.contains(&gid) {
            self.groups.push(gid);
        }
    }

    /// Remove user from supplementary group
    pub fn remove_from_group(&mut self, gid: Gid) {
        self.groups.retain(|&id| id != gid);
    }

    /// Check if user is in group (including primary group)
    pub fn in_group(&self, gid: Gid) -> bool {
        self.gid == gid || self.groups.contains(&gid)
    }
}

/// Group account information
#[derive(Debug, Clone)]
pub struct Group {
    /// Group name
    pub name: String,
    /// Group ID
    pub gid: Gid,
    /// Group password (rarely used)
    pub password: String,
    /// List of member usernames
    pub members: Vec<String>,
}

impl Group {
    /// Create a new root group (GID 0)
    pub fn new_root() -> Self {
        Self {
            name: "root".to_string(),
            gid: 0,
            password: "x".to_string(),
            members: vec!["root".to_string()],
        }
    }

    /// Create a new nobody group (GID 65534)
    pub fn new_nobody() -> Self {
        Self {
            name: "nobody".to_string(),
            gid: 65534,
            password: "x".to_string(),
            members: Vec::new(),
        }
    }

    /// Create a new regular group
    pub fn new_group(name: String, gid: Gid) -> Self {
        Self {
            name,
            gid,
            password: "x".to_string(),
            members: Vec::new(),
        }
    }

    /// Convert group to /etc/group format entry
    /// Format: groupname:password:GID:user_list
    pub fn to_group_entry(&self) -> String {
        let members = if self.members.is_empty() {
            String::new()
        } else {
            self.members.join(",")
        };

        format!("{}:{}:{}:{}", self.name, self.password, self.gid, members)
    }

    /// Parse group from /etc/group format entry
    pub fn from_group_entry(entry: &str) -> Result<Self, String> {
        let parts: Vec<&str> = entry.split(':').collect();

        if parts.len() < 4 {
            return Err(format!(
                "Invalid group entry: expected 4 fields, got {}",
                parts.len()
            ));
        }

        let gid = parts[2]
            .parse::<Gid>()
            .map_err(|e| format!("Invalid GID '{}': {}", parts[2], e))?;

        let members = if parts[3].is_empty() {
            Vec::new()
        } else {
            parts[3].split(',').map(|s| s.to_string()).collect()
        };

        Ok(Self {
            name: parts[0].to_string(),
            password: parts[1].to_string(),
            gid,
            members,
        })
    }

    /// Add user to group
    pub fn add_member(&mut self, username: &str) {
        if !self.members.contains(&username.to_string()) {
            self.members.push(username.to_string());
        }
    }

    /// Remove user from group
    pub fn remove_member(&mut self, username: &str) {
        self.members.retain(|name| name != username);
    }

    /// Check if user is member of group
    pub fn has_member(&self, username: &str) -> bool {
        self.members.contains(&username.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_passwd_serialization() {
        let user = User::new_root();
        let entry = user.to_passwd_entry();
        assert_eq!(entry, "root:x:0:0:root:/root:/bin/aish");

        let parsed = User::from_passwd_entry(&entry).unwrap();
        assert_eq!(parsed.name, "root");
        assert_eq!(parsed.uid, 0);
        assert_eq!(parsed.gid, 0);
        assert_eq!(parsed.home, "/root");
        assert_eq!(parsed.shell, "/bin/aish");
    }

    #[test]
    fn test_user_new_user() {
        let user = User::new_user("alice".to_string(), 1000, 1000);
        assert_eq!(user.name, "alice");
        assert_eq!(user.uid, 1000);
        assert_eq!(user.gid, 1000);
        assert_eq!(user.home, "/home/alice");
        assert_eq!(user.shell, "/bin/aish");
        assert_eq!(user.groups, vec![1000]);
    }

    #[test]
    fn test_user_groups() {
        let mut user = User::new_user("bob".to_string(), 1001, 1001);

        assert!(user.in_group(1001)); // Primary group
        assert!(!user.in_group(2000));

        user.add_to_group(2000);
        assert!(user.in_group(2000));

        user.remove_from_group(2000);
        assert!(!user.in_group(2000));
    }

    #[test]
    fn test_group_serialization() {
        let mut group = Group::new_root();
        group.add_member("admin");

        let entry = group.to_group_entry();
        assert_eq!(entry, "root:x:0:admin");

        let parsed = Group::from_group_entry(&entry).unwrap();
        assert_eq!(parsed.name, "root");
        assert_eq!(parsed.gid, 0);
        assert!(parsed.has_member("admin"));
    }

    #[test]
    fn test_group_empty_members() {
        let group = Group::new_nobody();
        let entry = group.to_group_entry();
        assert_eq!(entry, "nobody:x:65534:");

        let parsed = Group::from_group_entry(&entry).unwrap();
        assert_eq!(parsed.name, "nobody");
        assert_eq!(parsed.gid, 65534);
        assert!(parsed.members.is_empty());
    }

    #[test]
    fn test_group_multiple_members() {
        let mut group = Group::new_group("users".to_string(), 100);
        group.add_member("alice");
        group.add_member("bob");
        group.add_member("charlie");

        let entry = group.to_group_entry();
        // Order might vary, but should contain all members
        assert!(entry.starts_with("users:x:100:"));

        let parsed = Group::from_group_entry(&entry).unwrap();
        assert_eq!(parsed.name, "users");
        assert_eq!(parsed.gid, 100);
        assert!(parsed.has_member("alice"));
        assert!(parsed.has_member("bob"));
        assert!(parsed.has_member("charlie"));
    }

    #[test]
    fn test_invalid_passwd_entry() {
        // Too few fields
        assert!(User::from_passwd_entry("root:x:0").is_err());

        // Invalid UID
        assert!(User::from_passwd_entry("root:x:invalid:0:::/bin/aish").is_err());

        // Invalid GID
        assert!(User::from_passwd_entry("root:x:0:invalid:::/bin/aish").is_err());
    }

    #[test]
    fn test_invalid_group_entry() {
        // Too few fields
        assert!(Group::from_group_entry("root:x").is_err());

        // Invalid GID
        assert!(Group::from_group_entry("root:x:invalid:").is_err());
    }
}
