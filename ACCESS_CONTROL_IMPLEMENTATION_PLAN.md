# AIiX Access Control - Detailed Implementation Plan

## 📋 Phase 1: Foundation Implementation (Week 1)

### **Task 1.1: Create Access Control Types Module**
**File**: `src/access/types.rs`
```rust
// Type definitions
pub type Uid = u32;
pub type Gid = u32;
pub type Mode = u16;

// Special UID/GID values
pub const ROOT_UID: Uid = 0;
pub const ROOT_GID: Gid = 0;
pub const NOBODY_UID: Uid = 65534;
pub const NOBODY_GID: Gid = 65534;

// Permission constants (matching Linux)
pub const S_ISUID: Mode = 0o4000;  // set-user-ID bit
pub const S_ISGID: Mode = 0o2000;  // set-group-ID bit
pub const S_ISVTX: Mode = 0o1000;  // sticky bit

// Owner permissions
pub const S_IRWXU: Mode = 0o0700;
pub const S_IRUSR: Mode = 0o0400;
pub const S_IWUSR: Mode = 0o0200;
pub const S_IXUSR: Mode = 0o0100;

// Group permissions
pub const S_IRWXG: Mode = 0o0070;
pub const S_IRGRP: Mode = 0o0040;
pub const S_IWGRP: Mode = 0o0020;
pub const S_IXGRP: Mode = 0o0010;

// Others permissions
pub const S_IRWXO: Mode = 0o0007;
pub const S_IROTH: Mode = 0o0004;
pub const S_IWOTH: Mode = 0o0002;
pub const S_IXOTH: Mode = 0o0001;

// Helper functions
pub fn mode_to_string(mode: Mode) -> String;
pub fn string_to_mode(s: &str) -> Result<Mode, String>;
pub fn default_file_mode() -> Mode { 0o644 }  // rw-r--r--
pub fn default_dir_mode() -> Mode { 0o755 }   // rwxr-xr-x
```

### **Task 1.2: Update Filesystem Structures**
**File**: `src/fs/mod.rs`
```rust
// Add to File struct:
pub struct File {
    pub name: String,
    pub content: Vec<u8>,
    pub size: usize,
    pub mode: Mode,     // NEW
    pub uid: Uid,       // NEW
    pub gid: Gid,       // NEW
    pub created: u64,
    pub modified: u64,
    pub accessed: u64,
}

// Add to Directory struct:
pub struct Directory {
    pub name: String,
    pub entries: Vec<FsEntry>,
    pub mode: Mode,     // NEW
    pub uid: Uid,       // NEW
    pub gid: Gid,       // NEW
    pub created: u64,
    pub modified: u64,
    pub accessed: u64,
}

// Add methods to FileSystem:
impl FileSystem {
    pub fn set_file_mode(&mut self, path: &str, mode: Mode) -> Result<(), String>;
    pub fn set_file_owner(&mut self, path: &str, uid: Uid, gid: Gid) -> Result<(), String>;
    pub fn get_file_mode(&self, path: &str) -> Result<Mode, String>;
    pub fn get_file_owner(&self, path: &str) -> Result<(Uid, Gid), String>;
    
    // Update create_file and create_dir to use defaults
    pub fn create_file(&mut self, path: &str, content: &[u8]) -> Result<(), String> {
        // Use default mode and root ownership
        self.create_file_with_mode(path, content, default_file_mode(), ROOT_UID, ROOT_GID)
    }
}
```

### **Task 1.3: Create Process Context**
**File**: `src/access/context.rs`
```rust
use crate::access::types::{Uid, Gid, Mode};

pub struct ProcessContext {
    pub pid: u64,                // From existing ProcessId
    pub uid: Uid,                // Real UID
    pub euid: Uid,               // Effective UID
    pub gid: Gid,                // Real GID
    pub egid: Gid,               // Effective GID
    pub supplementary_gids: Vec<Gid>,
    pub umask: Mode,             // Default permission mask
}

impl ProcessContext {
    pub fn new_root() -> Self {
        Self {
            pid: 1,
            uid: ROOT_UID,
            euid: ROOT_UID,
            gid: ROOT_GID,
            egid: ROOT_GID,
            supplementary_gids: vec![ROOT_GID],
            umask: 0o022,  // Default umask: remove write for group/others
        }
    }
    
    pub fn new_user(uid: Uid, gid: Gid) -> Self;
    pub fn is_root(&self) -> bool { self.euid == ROOT_UID }
    pub fn in_group(&self, gid: Gid) -> bool;
}
```

### **Task 1.4: Update Shell Initialization**
**File**: `src/shell/mod.rs`
```rust
// Add to Aish struct:
pub struct Aish {
    // ... existing fields ...
    pub context: ProcessContext,  // NEW
}

// Update shell initialization:
impl Aish {
    pub fn new() -> Self {
        // Start as root for now
        let context = ProcessContext::new_root();
        
        Aish {
            // ... existing initialization ...
            context,
        }
    }
}
```

## 📋 Phase 2: User/Group Database (Week 2)

### **Task 2.1: User and Group Structures**
**File**: `src/access/user.rs`
```rust
pub struct User {
    pub name: String,           // Username
    pub uid: Uid,              // User ID
    pub gid: Gid,              // Primary group ID
    pub home: String,          // Home directory
    pub shell: String,         // Default shell
    pub gecos: String,         // User info (full name, etc.)
    pub password: String,      // Plaintext for now (will be hashed later)
    pub groups: Vec<Gid>,      // Supplementary groups
}

pub struct Group {
    pub name: String,          // Group name
    pub gid: Gid,              // Group ID
    pub password: String,      // Group password (rarely used)
    pub members: Vec<String>,  // Member usernames
}

impl User {
    pub fn new_root() -> Self;
    pub fn new_nobody() -> Self;
    pub fn to_passwd_entry(&self) -> String;
    pub fn from_passwd_entry(entry: &str) -> Result<Self, String>;
}

impl Group {
    pub fn new_root() -> Self;
    pub fn new_nobody() -> Self;
    pub fn to_group_entry(&self) -> String;
    pub fn from_group_entry(entry: &str) -> Result<Self, String>;
}
```

### **Task 2.2: Database Management**
**File**: `src/access/database.rs`
```rust
pub struct UserDatabase {
    users: HashMap<Uid, User>,
    users_by_name: HashMap<String, Uid>,
    groups: HashMap<Gid, Group>,
    groups_by_name: HashMap<String, Gid>,
}

impl UserDatabase {
    pub fn new() -> Self;
    
    pub fn load_from_filesystem(&mut self, fs: &FileSystem) -> Result<(), String> {
        // Load /etc/passwd
        let passwd_content = fs.read_file("/etc/passwd")?;
        for line in String::from_utf8_lossy(&passwd_content).lines() {
            let user = User::from_passwd_entry(line)?;
            self.add_user(user)?;
        }
        
        // Load /etc/group
        let group_content = fs.read_file("/etc/group")?;
        for line in String::from_utf8_lossy(&group_content).lines() {
            let group = Group::from_group_entry(line)?;
            self.add_group(group)?;
        }
        
        Ok(())
    }
    
    pub fn save_to_filesystem(&self, fs: &mut FileSystem) -> Result<(), String>;
    pub fn authenticate(&self, username: &str, password: &str) -> Option<Uid>;
    pub fn get_user_by_uid(&self, uid: Uid) -> Option<&User>;
    pub fn get_user_by_name(&self, name: &str) -> Option<&User>;
    pub fn get_group_by_gid(&self, gid: Gid) -> Option<&Group>;
    pub fn get_group_by_name(&self, name: &str) -> Option<&Group>;
}
```

### **Task 2.3: Create Default Database Files**
**File**: `src/fs/mod.rs` (in initialization)
```rust
impl FileSystem {
    pub fn init_with_defaults() -> Self {
        let mut fs = Self::new();
        
        // Create default directories with permissions
        fs.create_dir_with_mode("/", 0o755, ROOT_UID, ROOT_GID);
        fs.create_dir_with_mode("/etc", 0o755, ROOT_UID, ROOT_GID);
        fs.create_dir_with_mode("/root", 0o700, ROOT_UID, ROOT_GID);  // Private root home
        fs.create_dir_with_mode("/home", 0o755, ROOT_UID, ROOT_GID);
        
        // Create default user database files
        let passwd = "root:x:0:0:root:/root:/bin/aish\n\
                      nobody:x:65534:65534:nobody:/:/bin/nologin\n";
        
        let group = "root:x:0:root\n\
                     users:x:100:\n\
                     nobody:x:65534:\n";
        
        fs.create_file_with_mode("/etc/passwd", passwd.as_bytes(), 0o644, ROOT_UID, ROOT_GID);
        fs.create_file_with_mode("/etc/group", group.as_bytes(), 0o644, ROOT_UID, ROOT_GID);
        
        fs
    }
}
```

## 📋 Phase 3: Permission System (Week 3)

### **Task 3.1: Access Checker Implementation**
**File**: `src/access/checker.rs`
```rust
pub enum AccessType {
    Read,
    Write,
    Execute,
    Delete,     // For directories (unlink/rmdir)
    Search,     // For directories (traverse/access)
}

pub struct AccessChecker;

impl AccessChecker {
    pub fn check_file_access(
        process: &ProcessContext,
        file_uid: Uid,
        file_gid: Gid,
        file_mode: Mode,
        access_type: AccessType,
    ) -> bool {
        // 1. Root can do almost anything
        if process.is_root() {
            // Root can read/write/execute anything
            // Only restriction: can't delete from sticky directory unless owner
            if let AccessType::Delete = access_type {
                // Check sticky bit for directories
                if file_mode & S_ISVTX != 0 && process.uid != file_uid {
                    return false;
                }
            }
            return true;
        }
        
        // 2. Check owner permissions
        if process.uid == file_uid {
            return match access_type {
                AccessType::Read => file_mode & S_IRUSR != 0,
                AccessType::Write => file_mode & S_IWUSR != 0,
                AccessType::Execute => file_mode & S_IXUSR != 0,
                AccessType::Delete => true,  // Owner can always delete their files
                AccessType::Search => file_mode & S_IXUSR != 0,  // Execute = search for dirs
            };
        }
        
        // 3. Check group permissions
        if process.gid == file_gid || process.supplementary_gids.contains(&file_gid) {
            return match access_type {
                AccessType::Read => file_mode & S_IRGRP != 0,
                AccessType::Write => file_mode & S_IWGRP != 0,
                AccessType::Execute => file_mode & S_IXGRP != 0,
                AccessType::Delete => false,  // Non-owner can't delete
                AccessType::Search => file_mode & S_IXGRP != 0,
            };
        }
        
        // 4. Check other permissions
        match access_type {
            AccessType::Read => file_mode & S_IROTH != 0,
            AccessType::Write => file_mode & S_IWOTH != 0,
            AccessType::Execute => file_mode & S_IXOTH != 0,
            AccessType::Delete => false,  // Others can't delete
            AccessType::Search => file_mode & S_IXOTH != 0,
        }
    }
    
    pub fn check_directory_delete(
        process: &ProcessContext,
        dir_uid: Uid,
        dir_gid: Gid,
        dir_mode: Mode,
        file_uid: Uid,  // UID of file being deleted
    ) -> bool {
        // Special handling for sticky directories
        if dir_mode & S_ISVTX != 0 {
            // In sticky directory, only owner of file or directory can delete
            return process.uid == file_uid || process.uid == dir_uid || process.is_root();
        }
        
        // Normal directory: need write permission on directory
        Self::check_file_access(process, dir_uid, dir_gid, dir_mode, AccessType::Write)
    }
}
```

### **Task 3.2: Integrate Permission Checks into Filesystem**
**File**: `src/fs/mod.rs`
```rust
impl FileSystem {
    pub fn read_file_with_context(&self, path: &str, context: &ProcessContext) -> Result<Vec<u8>, String> {
        let file = self.get_file(path)?;
        
        if !AccessChecker::check_file_access(
            context,
            file.uid,
            file.gid,
            file.mode,
            AccessType::Read,
        ) {
            return Err(format!("Permission denied: {}", path));
        }
        
        Ok(file.content.clone())
    }
    
    pub fn write_file_with_context(&mut self, path: &str, content: &[u8], context: &ProcessContext) -> Result<(), String> {
        let file = self.get_file_mut(path)?;
        
        if !AccessChecker::check_file_access(
            context,
            file.uid,
            file.gid,
            file.mode,
            AccessType::Write,
        ) {
            return Err(format!("Permission denied: {}", path));
        }
        
        file.content = content.to_vec();
        file.size = content.len();
        file.modified = get_current_timestamp();
        Ok(())
    }
    
    // Similar for delete_file, create_file_in_dir, etc.
}
```

### **Task 3.3: Update Shell to Use Context**
**File**: `src/shell/mod.rs`
```rust
impl Aish {
    fn execute_command(&mut self, command: &str, args: &[String]) -> Result<(), String> {
        // All filesystem operations should use self.context
        match command {
            "cat" => {
                let content = self.fs.read_file_with_context(&args[0], &self.context)?;
                self.output(&String::from_utf8_lossy(&content));
            }
            "touch" => {
                if self.fs.file_exists(&args[0]) {
                    // Update timestamp if we have write permission
                    let _ = self.fs.write_file_with_context(&args[0], b"", &self.context);
                } else {
                    // Create with default permissions using umask
                    let mode = default_file_mode() & !self.context.umask;
                    self.fs.create_file_with_mode(&args[0], b"", mode, self.context.uid, self.context.gid)?;
                }
            }
            // ... other commands
        }
        Ok(())
    }
}
```

## 📋 Phase 4: Shell Commands (Week 4)

### **Task 4.1: Implement `chmod` Command**
**File**: `src/shell/commands/chmod.rs`
```rust
pub fn cmd_chmod(args: &[String], fs: &mut FileSystem, context: &ProcessContext) -> Result<(), String> {
    if args.len() < 2 {
        return Err("Usage: chmod <mode> <file>".to_string());
    }
    
    let mode_str = &args[0];
    let path = &args[1];
    
    // Parse mode (octal or symbolic)
    let mode = if mode_str.starts_with(|c: char| c.is_ascii_digit()) {
        // Octal mode
        u16::from_str_radix(mode_str, 8).map_err(|e| format!("Invalid mode: {}", e))?
    } else {
        // Symbolic mode (u+rwx, g-w, o=x, etc.)
        parse_symbolic_mode(mode_str)?
    };
    
    // Check if user can change permissions
    // Only root or file owner can change permissions
    let (file_uid, _) = fs.get_file_owner(path)?;
    if !context.is_root() && context.uid != file_uid {
        return Err("Permission denied".to_string());
    }
    
    fs.set_file_mode(path, mode)
}

fn parse_symbolic_mode(s: &str) -> Result<u16, String> {
    // Implement symbolic mode parsing:
    // u=rwx,g=rx,o=  or  a+r, a-x, etc.
    // This is complex but follows POSIX chmod syntax
    unimplemented!("Symbolic mode parsing")
}
```

### **Task 4.2: Implement `chown` Command**
**File**: `src/shell/commands/chown.rs`
```rust
pub fn cmd_chown(args: &[String], fs: &mut FileSystem, context: &ProcessContext, db: &UserDatabase) -> Result<(), String> {
    if args.len() < 2 {
        return Err("Usage: chown <owner>[:group] <file>".to_string());
    }
    
    let ownership = &args[0];
    let path = &args[1];
    
    // Parse owner[:group] syntax
    let (owner_str, group_str) = parse_ownership_spec(ownership)?;
    
    // Resolve owner UID
    let uid = if let Ok(uid) = owner_str.parse::<Uid>() {
        uid
    } else {
        db.get_user_by_name(owner_str)
            .map(|u| u.uid)
            .ok_or_else(|| format!("User '{}' not found", owner_str))?
    };
    
    // Resolve group GID (if specified)
    let gid = if let Some(group_str) = group_str {
        if let Ok(gid) = group_str.parse::<Gid>() {
            gid
        } else {
            db.get_group_by_name(&group_str)
                .map(|g| g.gid)
                .ok_or_else(|| format!("Group '{}' not found", group_str))?
        }
    } else {
        // Use owner's primary group
        db.get_user_by_uid(uid)
            .map(|u| u.gid)
            .unwrap_or(uid)  // Fallback to same as UID
    };
    
    // Only root can change ownership
    if !context.is_root() {
        return Err("Permission denied: only root can change file ownership".to_string());
    }
    
    fs.set_file_owner(path, uid, gid)
}
```

### **Task 4.3: Implement `ls -l` Output**
**File**: `src/shell/commands/ls.rs`
```rust
pub fn cmd_ls_long(args: &[String], fs: &FileSystem, context: &ProcessContext, db: &UserDatabase) -> Result<(), String> {
    let path = if args.is_empty() { "." } else { &args[0] };
    
    let entries = fs.list_directory(path)?;
    
    for entry in entries {
        match entry {
            FsEntry::File(file) => {
                // Format: -rw-r--r-- 1 root root 1234 Mar 19 10:00 filename
                let mode_str = mode_to_string(file.mode);
                let nlink = 1;  // Hard link count (always 1 for now)
                
                // Get owner and group names
                let owner_name = db.get_user_by_uid(file.uid)
                    .map(|u| u.name.clone())
                    .unwrap_or_else(|| file.uid.to_string());
                
                let group_name = db.get_group_by_gid(file.gid)
                    .map(|g| g.name.clone())
                    .unwrap_or_else(|| file.gid.to_string());
                
                let size = file.size;
                let timestamp = format_timestamp(file.modified);
                let name = &file.name;
                
                println!("{} {} {} {} {} {} {}", 
                    mode_str, nlink, owner_name, group_name, size, timestamp, name);
            }
            FsEntry::Directory(dir) => {
                // Similar but with 'd' at start of mode string
                let mode_str = format!("d{}", &mode_to_string(dir.mode)[1..]);
                // ... rest similar to file
            }
        }
    }
    
    Ok(())
}
```

### **Task 4.4: Implement `id`, `umask`, `groups` Commands**
**File**: `src/shell/commands/user.rs`
```rust
pub fn cmd_id(args: &[String], context: &ProcessContext, db: &UserDatabase) -> Result<(), String> {
    let user = db.get_user_by_uid(context.uid).unwrap();
    let primary_group = db.get_group_by_gid(context.gid).unwrap();
    
    println!("uid={}({}) gid={}({}) groups={}({})",
        context.uid, user.name,
        context.gid, primary_group.name,
        context.gid, primary_group.name);
    
    // Show supplementary groups
    for &gid in &context.supplementary_gids {
        if let Some(group) = db.get_group_by_gid(gid) {
            print!(",{}({})", gid, group.name);
        }
    }
    println!();
    
    Ok(())
}

pub fn cmd_umask(args: &[String], context: &mut ProcessContext) -> Result<(), String> {
    if args.is_empty() {
        // Show current umask
        println!("{:04o}", context.umask);
    } else {
        // Set new umask
        let mask_str = &args[0];
        let mask = u16::from_str_radix(mask_str, 8)
            .map_err(|e| format!("Invalid umask: {}", e))?;
        
        if mask > 0o777 {
            return Err("Umask must be between 0000 and 0777".to_string());
        }
        
        context.umask = mask;
    }
    
    Ok(())
}
```

## 📋 Phase 5: Advanced Features (Week 5)

### **Task 5.1: Implement `su` Command**
**File**: `src/shell/commands/su.rs`
```rust
pub fn cmd_su(args: &[String], context: &mut ProcessContext, db: &UserDatabase) -> Result<(), String> {
    let username = if args.is_empty() { "root" } else { &args[0] };
    
    // Get target user
    let target_user = db.get_user_by_name(username)
        .ok_or_else(|| format!("User '{}' not found", username))?;
    
    // For now, allow any user to su (no password)
    // In future: add password authentication
    
    // Switch to target user
    context.uid = target_user.uid;
    context.euid = target_user.uid;
    context.gid = target_user.gid;
    context.egid = target_user.gid;
    
    // Get supplementary groups
    context.supplementary_gids = target_user.groups.clone();
    
    println!("Switched to user '{}'", target_user.name);
    
    // Update environment variables
    // USER, UID, HOME, etc.
    
    Ok(())
}
```

### **Task 5.2: User Management Commands**
**File**: `src/shell/commands/usermgmt.rs`
```rust
pub fn cmd_useradd(args: &[String], fs: &mut FileSystem, db: &mut UserDatabase, context: &ProcessContext) -> Result<(), String> {
    // Only root can add users
    if !context.is_root() {
        return Err("Permission denied: only root can add users".to_string());
    }
    
    if args.len() < 1 {
        return Err("Usage: useradd <username>".to_string());
    }
    
    let username = &args[0];
    
    // Check if user already exists
    if db.get_user_by_name(username).is_some() {
        return Err(format!("User '{}' already exists", username));
    }
    
    // Find next available UID (starting from 1000)
    let mut uid = 1000;
    while db.get_user_by_uid(uid).is_some() {
        uid += 1;
    }
    
    // Create user with default settings
    let user = User {
        name: username.clone(),
        uid,
        gid: uid,  // Primary GID same as UID (user private group)
        home: format!("/home/{}", username),
        shell: "/bin/aish".to_string(),
        gecos: "".to_string(),
        password: "x".to_string(),  // No password initially
        groups: vec![uid],  // Belongs to its own group
    };
    
    // Add to database
    db.add_user(user)?;
    
    // Create home directory
    fs.create_dir_with_mode(&format!("/home/{}", username), 0o700, uid, uid)?;
    
    // Save database
    db.save_to_filesystem(fs)?;
    
    println!("User '{}' added with UID {}", username, uid);
    
    Ok(())
}
```

### **Task 5.3: Login System**
**File**: `src/shell/login.rs`
```rust
pub fn login_prompt(fs: &FileSystem, db: &UserDatabase) -> Result<ProcessContext, String> {
    println!("AIiX Login");
    
    // For now, just start as root
    // In future: prompt for username/password
    
    let mut context = ProcessContext::new_root();
    
    // Load user database
    let mut db = UserDatabase::new();
    db.load_from_filesystem(fs)?;
    
    // Set environment variables
    let user = db.get_user_by_uid(context.uid).unwrap();
    
    // Set HOME, USER, etc.
    
    Ok(context)
}
```

## 🧪 Testing Strategy

### **Test Files:**
1. `test_access_basic.sh` - Test basic permission functionality
2. `test_chmod_chown.sh` - Test permission/ownership changes
3. `test_user_management.sh` - Test user/group commands
4. `test_permission_enforcement.sh` - Test access denial

### **Test Scenarios:**
```bash
# Test 1: Basic permissions
touch test.txt
chmod 644 test.txt
ls -l test.txt  # Should show -rw-r--r--

# Test 2: Ownership
chown nobody test.txt
ls -l test.txt  # Should show owner nobody

# Test 3: Access denial
su nobody
cat test.txt    # Should work (read allowed)
echo "test" > test.txt  # Should fail (write denied)

# Test 4: Directory permissions
mkdir testdir
chmod 755 testdir
cd testdir      # Should work (execute permission)
touch file.txt  # Should work (write permission on dir)

# Test 5: Sticky bit
chmod +t testdir
# Try deleting others' files (should fail unless root or file owner)
```

## 🚀 Integration with Existing System

### **Backward Compatibility:**
1. **Phase 1**: Add fields with defaults (root ownership, 755/644 permissions)
2. **Phase 2**: Load database but don't enforce
3. **Phase 3**: Add permission checks but allow all for root
4. **Phase 4**: Gradually enforce for non-root operations
5. **Phase 5**: Full enforcement

### **Command Count Update:**
Current: 20 commands
After implementation: ~30 commands (+10 new commands)

New commands:
1. `chmod` - Change file permissions
2. `chown` - Change file ownership  
3. `chgrp` - Change file group
4. `id` - Show user/group IDs
5. `umask` - Set default permission mask
6. `groups` - Show user's groups
7. `su` - Switch user
8. `useradd` - Add user (root only)
9. `groupadd` - Add group (root only)
10. `passwd` - Change password

## 📊 Success Criteria

### **Minimum Viable Product (MVP):**
1. ✅ Files have permission bits (mode, uid, gid)
2. ✅ `chmod` and `chown` commands work
3. ✅ `ls -l` shows permissions correctly
4. ✅ Root can do everything, non-root restricted
5. ✅ Basic user database (/etc/passwd, /etc/group)

### **Complete Implementation:**
1. ✅ All 10 new commands work
2. ✅ Full POSIX permission checking
3. ✅ User switching with `su`
4. ✅ User/group management commands
5. ✅ Persistence across reboots
6. ✅ Comprehensive test suite
7. ✅ Documentation and demo scripts

## 🎯 Next Steps After Implementation

1. **Password hashing** - Add SHA-256 or bcrypt
2. **Shadow passwords** - Separate `/etc/shadow` file
3. **Capabilities** - Fine-grained privilege system
4. **PAM** - Pluggable Authentication Modules
5. **ACLs** - Access Control Lists
6. **SELinux** - Mandatory Access Control

This implementation will make AIiX a **true multi-user operating system** with professional access control, ready for real-world use cases.