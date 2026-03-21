# AIiX Access Control Implementation Plan

## 🎯 Goal
Implement proper POSIX-style access control in AIiX x86_64 UEFI OS with:
1. **User and group management** (UID/GID)
2. **File permissions** (read/write/execute for owner/group/others)
3. **Permission-changing commands** (chmod, chown)
4. **User authentication** (basic for now, extensible)
5. **Integration with existing shell and filesystem**

## 📚 Research Summary (Linux Implementation)

### **Key Linux Concepts:**
1. **Users and Groups**:
   - Each user has a **UID** (User ID) and primary **GID** (Group ID)
   - Users can belong to multiple groups
   - Special users: root (UID 0), nobody (UID 65534)

2. **File Permissions**:
   - **9 permission bits**: rwx for owner, group, others
   - **3 special bits**: setuid (SUID), setgid (SGID), sticky bit
   - Represented as octal: 0755 = rwxr-xr-x

3. **Data Structures**:
   - `struct stat`: Contains `st_mode`, `st_uid`, `st_gid`
   - `mode_t`: 16-bit type for permission bits
   - `uid_t`, `gid_t`: 32-bit types for user/group IDs

4. **System Files**:
   - `/etc/passwd`: User database (name:password:UID:GID:GECOS:home:shell)
   - `/etc/group`: Group database (name:password:GID:user_list)
   - `/etc/shadow`: Secure password storage (not in initial implementation)

5. **System Calls**:
   - `chmod()`: Change file permissions
   - `chown()`: Change file ownership
   - `getuid()`, `getgid()`: Get current user/group IDs
   - `setuid()`, `setgid()`: Change effective IDs (privileged)

## 🏗️ AIiX Architecture Design

### **1. Core Data Structures**

#### **User/Group Types:**
```rust
// In src/types.rs or src/access/mod.rs
pub type Uid = u32;
pub type Gid = u32;
pub type Mode = u16;  // 16-bit mode like Linux

// Special UID/GID values
pub const ROOT_UID: Uid = 0;
pub const ROOT_GID: Gid = 0;
pub const NOBODY_UID: Uid = 65534;
pub const NOBODY_GID: Gid = 65534;
```

#### **Permission Constants (matching Linux):**
```rust
// File mode constants (octal)
pub const S_ISUID: Mode = 0o4000;  // set-user-ID bit
pub const S_ISGID: Mode = 0o2000;  // set-group-ID bit  
pub const S_ISVTX: Mode = 0o1000;  // sticky bit

// Owner permissions
pub const S_IRWXU: Mode = 0o0700;  // owner: read, write, execute
pub const S_IRUSR: Mode = 0o0400;  // owner: read
pub const S_IWUSR: Mode = 0o0200;  // owner: write
pub const S_IXUSR: Mode = 0o0100;  // owner: execute

// Group permissions
pub const S_IRWXG: Mode = 0o0070;  // group: read, write, execute
pub const S_IRGRP: Mode = 0o0040;  // group: read
pub const S_IWGRP: Mode = 0o0020;  // group: write
pub const S_IXGRP: Mode = 0o0010;  // group: execute

// Others permissions
pub const S_IRWXO: Mode = 0o0007;  // others: read, write, execute
pub const S_IROTH: Mode = 0o0004;  // others: read
pub const S_IWOTH: Mode = 0o0002;  // others: write
pub const S_IXOTH: Mode = 0o0001;  // others: execute
```

#### **User Structure:**
```rust
pub struct User {
    pub name: String,           // Username
    pub uid: Uid,              // User ID
    pub gid: Gid,              // Primary group ID
    pub home: String,          // Home directory
    pub shell: String,         // Default shell
    pub groups: Vec<Gid>,      // Supplementary groups
}

pub struct Group {
    pub name: String,          // Group name
    pub gid: Gid,              // Group ID
    pub members: Vec<String>,  // Member usernames
}
```

#### **Enhanced File Metadata:**
```rust
// Update existing File struct in src/fs/mod.rs
pub struct File {
    pub name: String,
    pub content: Vec<u8>,
    pub size: usize,
    pub mode: Mode,           // NEW: Permission bits
    pub uid: Uid,             // NEW: Owner UID
    pub gid: Gid,             // NEW: Owner GID
    pub created: u64,         // Creation timestamp
    pub modified: u64,        // Modification timestamp
    pub accessed: u64,        // Access timestamp
}

pub struct Directory {
    pub name: String,
    pub entries: Vec<FsEntry>,
    pub mode: Mode,           // NEW: Permission bits
    pub uid: Uid,             // NEW: Owner UID  
    pub gid: Gid,             // NEW: Owner GID
    pub created: u64,
    pub modified: u64,
    pub accessed: u64,
}
```

### **2. User/Group Database**

#### **Initial Database Files:**
```
/etc/passwd format:
  username:password:UID:GID:GECOS:home:shell
  root:x:0:0:root:/root:/bin/aish
  nobody:x:65534:65534:nobody:/:/bin/nologin

/etc/group format:
  groupname:password:GID:user_list
  root:x:0:root
  users:x:100:
  nobody:x:65534:
```

#### **Database Management:**
```rust
pub struct UserDatabase {
    users: HashMap<Uid, User>,
    users_by_name: HashMap<String, Uid>,
    groups: HashMap<Gid, Group>,
    groups_by_name: HashMap<String, Gid>,
}

impl UserDatabase {
    pub fn new() -> Self;
    pub fn load_from_filesystem(&mut self, fs: &FileSystem);
    pub fn save_to_filesystem(&self, fs: &mut FileSystem);
    pub fn get_user_by_uid(&self, uid: Uid) -> Option<&User>;
    pub fn get_user_by_name(&self, name: &str) -> Option<&User>;
    pub fn authenticate(&self, username: &str, password: &str) -> Option<Uid>;
    pub fn create_user(&mut self, name: String, uid: Uid, gid: Gid) -> Result<(), String>;
    pub fn create_group(&mut self, name: String, gid: Gid) -> Result<(), String>;
}
```

### **3. Process Context (Current User)**

#### **Enhanced Process Control:**
```rust
// Update src/process.rs or create src/access/context.rs
pub struct ProcessContext {
    pub pid: ProcessId,
    pub uid: Uid,           // Real UID
    pub euid: Uid,          // Effective UID (for setuid)
    pub gid: Gid,           // Real GID
    pub egid: Gid,          // Effective GID (for setgid)
    pub supplementary_gids: Vec<Gid>,
    pub umask: Mode,        // Default permission mask
}

impl ProcessContext {
    pub fn new_root() -> Self;  // Root process
    pub fn new_user(uid: Uid, gid: Gid) -> Self;
    pub fn can_access_file(&self, file: &File, access_type: AccessType) -> bool;
    pub fn is_root(&self) -> bool { self.euid == ROOT_UID }
}
```

### **4. Permission Checking System**

#### **Access Types:**
```rust
pub enum AccessType {
    Read,
    Write,
    Execute,
    Delete,     // For directories
    Search,     // For directories (traverse)
}

pub struct AccessChecker;

impl AccessChecker {
    pub fn check_access(
        process: &ProcessContext,
        file_uid: Uid,
        file_gid: Gid,
        file_mode: Mode,
        access_type: AccessType,
    ) -> bool {
        // Implementation:
        // 1. If process is root (euid == 0), allow all (except sticky dir delete)
        // 2. Check owner permissions (if process.uid == file_uid)
        // 3. Check group permissions (if process.gid == file_gid or in supplementary)
        // 4. Check other permissions
        // 5. Special handling for sticky directories
    }
    
    pub fn mode_to_string(mode: Mode) -> String;
    pub fn string_to_mode(s: &str) -> Result<Mode, String>;
}
```

### **5. Shell Integration**

#### **New Shell Commands:**
1. **`whoami`** - Already exists, show current user
2. **`id`** - Show UID, GID, groups
3. **`chmod`** - Change file permissions
4. **`chown`** - Change file ownership
5. **`chgrp`** - Change file group
6. **`umask`** - Set default permission mask
7. **`su`** - Switch user (basic)
8. **`groups`** - Show user's groups
9. **`passwd`** - Change password (basic)
10. **`useradd`** - Add user (root only)
11. **`groupadd`** - Add group (root only)

#### **Updated Commands:**
- **`ls`** - Show permissions (like `ls -l`)
- **`mkdir`** - Use umask for default permissions
- **`touch`** - Use umask for default permissions

## 📋 Implementation Phases

### **Phase 1: Foundation (Week 1)**
1. **Data structures** - Implement Uid, Gid, Mode types and constants
2. **Enhanced filesystem** - Add mode, uid, gid to File and Directory
3. **Process context** - Add uid/gid to process control block
4. **Basic permission checking** - Simple root/non-root distinction

### **Phase 2: User/Group Database (Week 2)**
1. **User/Group structs** - Implement User and Group with serialization
2. **Database files** - Create `/etc/passwd` and `/etc/group` in filesystem
3. **Database management** - Load/save users and groups
4. **Default users** - Create root and nobody users/groups

### **Phase 3: Permission System (Week 3)**
1. **Access checker** - Implement full POSIX permission checking
2. **File operations** - Add permission checks to all filesystem ops
3. **Directory permissions** - Implement execute=search for directories
4. **Special bits** - Implement SUID, SGID, sticky bit (basic)

### **Phase 4: Shell Commands (Week 4)**
1. **`chmod` command** - Change file permissions
2. **`chown` command** - Change file ownership
3. **`ls -l` output** - Show permissions in long format
4. **`id`, `whoami` enhancements** - Show UID/GID info
5. **`umask` command** - Set default permission mask

### **Phase 5: Advanced Features (Week 5)**
1. **`su` command** - Basic user switching
2. **User management** - `useradd`, `groupadd` commands
3. **Password system** - Basic `passwd` command (no encryption initially)
4. **Login system** - Simple authentication at shell start
5. **Environment variables** - `USER`, `UID`, `HOME`, etc.

## 🛠️ Technical Implementation Details

### **File Path: `src/access/mod.rs`**
```rust
// Main access control module
pub mod types;      // Uid, Gid, Mode, constants
pub mod user;       // User, Group structs
pub mod database;   // UserDatabase
pub mod checker;    // AccessChecker
pub mod context;    // ProcessContext
pub mod commands;   // Shell command implementations
```

### **Integration Points:**

1. **Filesystem** (`src/fs/mod.rs`):
   - Add permission fields to File and Directory
   - Add permission checks to all operations
   - Create default `/etc/passwd` and `/etc/group` on init

2. **Shell** (`src/shell/mod.rs`):
   - Add process context with uid/gid
   - Add new commands (chmod, chown, etc.)
   - Update existing commands (ls, mkdir, etc.)

3. **Process** (`src/process.rs`):
   - Add uid/gid fields to ProcessControlBlock
   - Initialize with appropriate user context

4. **System Calls** (future):
   - `chmod`, `chown`, `getuid`, `setuid` syscalls

### **Default Configuration:**

```rust
// Initial filesystem setup
fn create_default_users(fs: &mut FileSystem) {
    // /etc/passwd
    let passwd = "root:x:0:0:root:/root:/bin/aish\n\
                  nobody:x:65534:65534:nobody:/:/bin/nologin\n";
    
    // /etc/group  
    let group = "root:x:0:root\n\
                 users:x:100:\n\
                 nobody:x:65534:\n";
    
    fs.create_file("/etc/passwd", passwd.as_bytes());
    fs.create_file("/etc/group", group.as_bytes());
    
    // Set permissions
    fs.set_file_mode("/etc/passwd", 0o644);  // rw-r--r--
    fs.set_file_mode("/etc/group", 0o644);   // rw-r--r--
}
```

## 🔐 Security Considerations

### **Initial Simplifications:**
1. **No password encryption** - Store plaintext initially (for testing)
2. **No shadow file** - Simple `/etc/passwd` only
3. **No PAM** - Simple authentication in userspace
4. **No capabilities** - Simple root/non-root distinction

### **Future Enhancements:**
1. **Password hashing** - Add SHA-256 or bcrypt
2. **Shadow passwords** - Separate `/etc/shadow` file
3. **Capabilities** - Fine-grained privileges
4. **ACLs** - Access Control Lists (extended permissions)
5. **SELinux/AppArmor** - Mandatory Access Control

## 📊 Testing Strategy

### **Unit Tests:**
1. **Permission checking** - Test all permission combinations
2. **User database** - Test serialization/deserialization
3. **Command parsing** - Test chmod/chown argument parsing

### **Integration Tests:**
1. **Filesystem operations** - Test permission enforcement
2. **Shell commands** - Test chmod/chown functionality
3. **User switching** - Test su command

### **Demo Scripts:**
1. **`test_access_control.sh`** - Comprehensive access control test
2. **`demo_permissions.sh`** - Showcase permission features
3. **`security_demo.sh`** - Demonstrate security isolation

## 🚀 Migration Path from Current System

### **Step 1: Add fields without breaking changes**
- Add mode/uid/gid fields with default values
- Current code continues to work (all files owned by root)

### **Step 2: Gradual enforcement**
- Add permission checks but allow all for root
- Phase in enforcement file by file

### **Step 3: Full implementation**
- Complete permission system
- All commands updated
- Default non-root user

## 📈 Success Metrics

1. **✅ All 20 existing commands work** with permissions
2. **✅ New commands**: chmod, chown, id, umask work
3. **✅ `ls -l` shows permissions** correctly
4. **✅ Files created with umask** default permissions
5. **✅ Root can access everything**, non-root restricted
6. **✅ Permission changes persist** across reboots
7. **✅ Demo scripts showcase** access control features

## 🎯 Deliverables

### **Code:**
1. `src/access/` module with all access control code
2. Updated `src/fs/mod.rs` with permission fields
3. Updated `src/shell/mod.rs` with new commands
4. Updated `src/process.rs` with user context

### **Documentation:**
1. `ACCESS_CONTROL_IMPLEMENTATION.md` - Technical details
2. `PERMISSIONS_GUIDE.md` - User guide for permissions
3. Updated `README_X86_64.md` - Include access control features
4. `demo_access_control.sh` - Showcase script

### **Testing:**
1. Unit tests for permission checking
2. Integration tests for commands
3. Demo script showing features

## ⏱️ Timeline Estimate

- **Research & Planning**: 1 day (completed)
- **Phase 1 (Foundation)**: 3-4 days
- **Phase 2 (Database)**: 2-3 days  
- **Phase 3 (Permission System)**: 3-4 days
- **Phase 4 (Shell Commands)**: 3-4 days
- **Phase 5 (Advanced Features)**: 3-4 days
- **Testing & Documentation**: 2-3 days

**Total**: ~3 weeks for complete implementation

## 🎉 Expected Outcome

AIiX will have a **professional POSIX-compliant access control system** with:
- **User and group management** like real UNIX systems
- **File permissions** (rwx for owner/group/others)
- **Permission-changing commands** (chmod, chown)
- **Basic authentication** and user switching
- **Integration** with existing shell and filesystem

This will make AIiX a **true multi-user operating system** ready for more advanced features like networking, services, and real applications.