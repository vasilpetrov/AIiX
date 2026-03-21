//! User and group database management
//!
//! This module provides the UserDatabase struct for managing user and group
//! accounts, with loading/saving from/to /etc/passwd and /etc/group files.

use crate::access::types::{Gid, Uid};
use crate::access::user::{Group, User};
use crate::fs::FileSystem;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

/// User and group database
pub struct UserDatabase {
    /// Users indexed by UID
    users_by_uid: BTreeMap<Uid, User>,
    /// Users indexed by name
    users_by_name: BTreeMap<String, Uid>,
    /// Groups indexed by GID
    groups_by_gid: BTreeMap<Gid, Group>,
    /// Groups indexed by name
    groups_by_name: BTreeMap<String, Gid>,
}

impl UserDatabase {
    /// Create a new empty user database
    pub fn new() -> Self {
        Self {
            users_by_uid: BTreeMap::new(),
            users_by_name: BTreeMap::new(),
            groups_by_gid: BTreeMap::new(),
            groups_by_name: BTreeMap::new(),
        }
    }

    /// Create a new user database with default users (root, nobody)
    pub fn with_defaults() -> Self {
        let mut db = Self::new();

        // Add default users
        db.add_user(User::new_root()).unwrap();
        db.add_user(User::new_nobody()).unwrap();

        // Add default groups
        db.add_group(Group::new_root()).unwrap();
        db.add_group(Group::new_nobody()).unwrap();

        // Add a regular users group
        let users_group = Group::new_group("users".to_string(), 100);
        db.add_group(users_group).unwrap();

        db
    }

    /// Load user database from filesystem
    pub fn load_from_filesystem(
        &mut self,
        fs: &mut dyn crate::fs::FileSystemTrait,
    ) -> Result<(), String> {
        // Clear existing data
        self.users_by_uid.clear();
        self.users_by_name.clear();
        self.groups_by_gid.clear();
        self.groups_by_name.clear();

        // Load /etc/passwd
        if let Some(passwd_file) = fs.read_file("/etc/passwd") {
            let content = core::str::from_utf8(&passwd_file.data)
                .map_err(|e| format!("Invalid UTF-8 in /etc/passwd: {}", e))?;

            for line in content.lines() {
                if line.is_empty() || line.starts_with('#') {
                    continue; // Skip empty lines and comments
                }

                let user = User::from_passwd_entry(line)
                    .map_err(|e| format!("Error parsing /etc/passwd line '{}': {}", line, e))?;

                self.add_user(user)
                    .map_err(|e| format!("Error adding user from /etc/passwd: {}", e))?;
            }
        } else {
            return Err("/etc/passwd not found in filesystem".to_string());
        }

        // Load /etc/group
        if let Some(group_file) = fs.read_file("/etc/group") {
            let content = core::str::from_utf8(&group_file.data)
                .map_err(|e| format!("Invalid UTF-8 in /etc/group: {}", e))?;

            for line in content.lines() {
                if line.is_empty() || line.starts_with('#') {
                    continue; // Skip empty lines and comments
                }

                let group = Group::from_group_entry(line)
                    .map_err(|e| format!("Error parsing /etc/group line '{}': {}", line, e))?;

                self.add_group(group)
                    .map_err(|e| format!("Error adding group from /etc/group: {}", e))?;
            }
        } else {
            return Err("/etc/group not found in filesystem".to_string());
        }

        // Update user group memberships from group entries
        self.update_user_groups_from_groups()?;

        Ok(())
    }

    /// Save user database to filesystem
    pub fn save_to_filesystem(
        &self,
        fs: &mut dyn crate::fs::FileSystemTrait,
    ) -> Result<(), String> {
        // Build /etc/passwd content
        let mut passwd_lines = Vec::new();
        for uid in self.get_all_uids() {
            if let Some(user) = self.get_user_by_uid(uid) {
                passwd_lines.push(user.to_passwd_entry());
            }
        }
        let passwd_content = passwd_lines.join("\n") + "\n";

        // Build /etc/group content
        let mut group_lines = Vec::new();
        for gid in self.get_all_gids() {
            if let Some(group) = self.get_group_by_gid(gid) {
                group_lines.push(group.to_group_entry());
            }
        }
        let group_content = group_lines.join("\n") + "\n";

        // Write to filesystem
        if !fs.write_file("/etc/passwd", passwd_content.as_bytes()) {
            return Err("Failed to write /etc/passwd".to_string());
        }

        if !fs.write_file("/etc/group", group_content.as_bytes()) {
            return Err("Failed to write /etc/group".to_string());
        }

        Ok(())
    }

    /// Update user group memberships from group entries
    fn update_user_groups_from_groups(&mut self) -> Result<(), String> {
        // First, reset all users to only have their primary group
        for user in self.users_by_uid.values_mut() {
            user.groups = vec![user.gid];
        }

        // Then add supplementary groups from group memberships
        for group in self.groups_by_gid.values() {
            for member in &group.members {
                if let Some(uid) = self.users_by_name.get(member) {
                    if let Some(user) = self.users_by_uid.get_mut(uid) {
                        user.add_to_group(group.gid);
                    }
                }
            }
        }

        Ok(())
    }

    /// Add a user to the database
    pub fn add_user(&mut self, user: User) -> Result<(), String> {
        if self.users_by_uid.contains_key(&user.uid) {
            return Err(format!("User with UID {} already exists", user.uid));
        }

        if self.users_by_name.contains_key(&user.name) {
            return Err(format!("User '{}' already exists", user.name));
        }

        self.users_by_uid.insert(user.uid, user.clone());
        self.users_by_name.insert(user.name, user.uid);

        Ok(())
    }

    /// Add a group to the database
    pub fn add_group(&mut self, group: Group) -> Result<(), String> {
        if self.groups_by_gid.contains_key(&group.gid) {
            return Err(format!("Group with GID {} already exists", group.gid));
        }

        if self.groups_by_name.contains_key(&group.name) {
            return Err(format!("Group '{}' already exists", group.name));
        }

        self.groups_by_gid.insert(group.gid, group.clone());
        self.groups_by_name.insert(group.name, group.gid);

        Ok(())
    }

    /// Get user by UID
    pub fn get_user_by_uid(&self, uid: Uid) -> Option<&User> {
        self.users_by_uid.get(&uid)
    }

    /// Get user by name
    pub fn get_user_by_name(&self, name: &str) -> Option<&User> {
        self.users_by_name
            .get(name)
            .and_then(|uid| self.users_by_uid.get(uid))
    }

    /// Get mutable user by UID
    pub fn get_user_by_uid_mut(&mut self, uid: Uid) -> Option<&mut User> {
        self.users_by_uid.get_mut(&uid)
    }

    /// Get group by GID
    pub fn get_group_by_gid(&self, gid: Gid) -> Option<&Group> {
        self.groups_by_gid.get(&gid)
    }

    /// Get group by name
    pub fn get_group_by_name(&self, name: &str) -> Option<&Group> {
        self.groups_by_name
            .get(name)
            .and_then(|gid| self.groups_by_gid.get(gid))
    }

    /// Get mutable group by GID
    pub fn get_group_by_gid_mut(&mut self, gid: Gid) -> Option<&mut Group> {
        self.groups_by_gid.get_mut(&gid)
    }

    /// Authenticate user by username and password
    pub fn authenticate(&self, username: &str, password: &str) -> Option<Uid> {
        self.get_user_by_name(username)
            .filter(|user| user.check_password(password))
            .map(|user| user.uid)
    }

    /// Get all UIDs in the database
    pub fn get_all_uids(&self) -> Vec<Uid> {
        let mut uids: Vec<Uid> = self.users_by_uid.keys().cloned().collect();
        uids.sort();
        uids
    }

    /// Get all GIDs in the database
    pub fn get_all_gids(&self) -> Vec<Gid> {
        let mut gids: Vec<Gid> = self.groups_by_gid.keys().cloned().collect();
        gids.sort();
        gids
    }

    /// Get all usernames in the database
    pub fn get_all_usernames(&self) -> Vec<String> {
        let mut names: Vec<String> = self.users_by_name.keys().cloned().collect();
        names.sort();
        names
    }

    /// Get all group names in the database
    pub fn get_all_group_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.groups_by_name.keys().cloned().collect();
        names.sort();
        names
    }

    /// Find next available UID (starting from 1000)
    pub fn find_next_uid(&self) -> Uid {
        let mut uid = 1000;
        while self.users_by_uid.contains_key(&uid) {
            uid += 1;
        }
        uid
    }

    /// Find next available GID (starting from 100)
    pub fn find_next_gid(&self) -> Gid {
        let mut gid = 100;
        while self.groups_by_gid.contains_key(&gid) {
            gid += 1;
        }
        gid
    }

    /// Remove user by UID
    pub fn remove_user_by_uid(&mut self, uid: Uid) -> Result<(), String> {
        if let Some(user) = self.users_by_uid.remove(&uid) {
            self.users_by_name.remove(&user.name);
            Ok(())
        } else {
            Err(format!("User with UID {} not found", uid))
        }
    }

    /// Remove user by name
    pub fn remove_user_by_name(&mut self, name: &str) -> Result<(), String> {
        if let Some(uid) = self.users_by_name.remove(name) {
            self.users_by_uid.remove(&uid);
            Ok(())
        } else {
            Err(format!("User '{}' not found", name))
        }
    }

    /// Remove group by GID
    pub fn remove_group_by_gid(&mut self, gid: Gid) -> Result<(), String> {
        if let Some(group) = self.groups_by_gid.remove(&gid) {
            self.groups_by_name.remove(&group.name);
            Ok(())
        } else {
            Err(format!("Group with GID {} not found", gid))
        }
    }

    /// Remove group by name
    pub fn remove_group_by_name(&mut self, name: &str) -> Result<(), String> {
        if let Some(gid) = self.groups_by_name.remove(name) {
            self.groups_by_gid.remove(&gid);
            Ok(())
        } else {
            Err(format!("Group '{}' not found", name))
        }
    }

    /// Get number of users
    pub fn user_count(&self) -> usize {
        self.users_by_uid.len()
    }

    /// Get number of groups
    pub fn group_count(&self) -> usize {
        self.groups_by_gid.len()
    }

    /// Check if user exists by UID
    pub fn user_exists_by_uid(&self, uid: Uid) -> bool {
        self.users_by_uid.contains_key(&uid)
    }

    /// Check if user exists by name
    pub fn user_exists_by_name(&self, name: &str) -> bool {
        self.users_by_name.contains_key(name)
    }

    /// Check if group exists by GID
    pub fn group_exists_by_gid(&self, gid: Gid) -> bool {
        self.groups_by_gid.contains_key(&gid)
    }

    /// Check if group exists by name
    pub fn group_exists_by_name(&self, name: &str) -> bool {
        self.groups_by_name.contains_key(name)
    }

    /// Get username from UID
    pub fn get_username_from_uid(&self, uid: Uid) -> Option<String> {
        self.get_user_by_uid(uid).map(|u| u.name.clone())
    }

    /// Get group name from GID
    pub fn get_groupname_from_gid(&self, gid: Gid) -> Option<String> {
        self.get_group_by_gid(gid).map(|g| g.name.clone())
    }

    /// Get UID from username
    pub fn get_uid_from_username(&self, username: &str) -> Option<Uid> {
        self.users_by_name.get(username).copied()
    }

    /// Get GID from group name
    pub fn get_gid_from_groupname(&self, groupname: &str) -> Option<Gid> {
        self.groups_by_name.get(groupname).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::FileSystem;

    #[test]
    fn test_database_creation() {
        let db = UserDatabase::with_defaults();

        assert!(db.user_exists_by_uid(0));
        assert!(db.user_exists_by_name("root"));
        assert!(db.user_exists_by_uid(65534));
        assert!(db.user_exists_by_name("nobody"));

        assert!(db.group_exists_by_gid(0));
        assert!(db.group_exists_by_name("root"));
        assert!(db.group_exists_by_gid(65534));
        assert!(db.group_exists_by_name("nobody"));
        assert!(db.group_exists_by_gid(100));
        assert!(db.group_exists_by_name("users"));
    }

    #[test]
    fn test_add_remove_user() {
        let mut db = UserDatabase::new();

        let user = User::new_user("test".to_string(), 1000, 1000);
        assert!(db.add_user(user).is_ok());

        assert!(db.user_exists_by_uid(1000));
        assert!(db.user_exists_by_name("test"));
        assert_eq!(db.user_count(), 1);

        assert!(db.remove_user_by_uid(1000).is_ok());
        assert!(!db.user_exists_by_uid(1000));
        assert_eq!(db.user_count(), 0);

        // Test duplicate user
        let user1 = User::new_user("alice".to_string(), 1001, 1001);
        let user2 = User::new_user("alice".to_string(), 1002, 1002);

        assert!(db.add_user(user1).is_ok());
        assert!(db.add_user(user2).is_err()); // Duplicate name

        // Test duplicate UID
        let user3 = User::new_user("bob".to_string(), 1001, 1001);
        assert!(db.add_user(user3).is_err()); // Duplicate UID
    }

    #[test]
    fn test_add_remove_group() {
        let mut db = UserDatabase::new();

        let group = Group::new_group("test".to_string(), 1000);
        assert!(db.add_group(group).is_ok());

        assert!(db.group_exists_by_gid(1000));
        assert!(db.group_exists_by_name("test"));
        assert_eq!(db.group_count(), 1);

        assert!(db.remove_group_by_gid(1000).is_ok());
        assert!(!db.group_exists_by_gid(1000));
        assert_eq!(db.group_count(), 0);
    }

    #[test]
    fn test_find_next_ids() {
        let mut db = UserDatabase::new();

        // Add some users and groups
        db.add_user(User::new_user("user1".to_string(), 1000, 1000))
            .unwrap();
        db.add_user(User::new_user("user2".to_string(), 1001, 1001))
            .unwrap();
        db.add_group(Group::new_group("group1".to_string(), 100))
            .unwrap();
        db.add_group(Group::new_group("group2".to_string(), 101))
            .unwrap();

        assert_eq!(db.find_next_uid(), 1002);
        assert_eq!(db.find_next_gid(), 102);
    }

    #[test]
    fn test_authentication() {
        let mut db = UserDatabase::new();

        let mut user = User::new_user("alice".to_string(), 1000, 1000);
        user.set_password("secret");

        db.add_user(user).unwrap();

        assert_eq!(db.authenticate("alice", "secret"), Some(1000));
        assert_eq!(db.authenticate("alice", "wrong"), None);
        assert_eq!(db.authenticate("bob", "secret"), None);
    }

    #[test]
    fn test_get_all_methods() {
        let db = UserDatabase::with_defaults();

        let uids = db.get_all_uids();
        assert!(uids.contains(&0));
        assert!(uids.contains(&65534));

        let gids = db.get_all_gids();
        assert!(gids.contains(&0));
        assert!(gids.contains(&100));
        assert!(gids.contains(&65534));

        let usernames = db.get_all_usernames();
        assert!(usernames.contains(&"root".to_string()));
        assert!(usernames.contains(&"nobody".to_string()));

        let groupnames = db.get_all_group_names();
        assert!(groupnames.contains(&"root".to_string()));
        assert!(groupnames.contains(&"users".to_string()));
        assert!(groupnames.contains(&"nobody".to_string()));
    }
}
