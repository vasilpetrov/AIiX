# AIiX Version History

## Version 1.0.2 - Path and File System Fixes (March 20, 2025)

### 🐛 Critical Bug Fixes for File System and Path Handling

This version fixes critical path handling and file system bugs that were causing files to appear in multiple directories.

### What's Fixed

#### ✅ **Path Normalization Bug**
- **Problem**: Files created in `/home/user` appeared to also exist in `/root` and `/`
- **Root Cause**: `normalize_path()` didn't handle `..` at beginning of paths
- **Fix**: Updated logic to remove `..` at position 0 (beginning of path)

#### ✅ **File Type Display Bug**
- **Problem**: `ls -l` showed `--rw-r--r--` instead of `-rw-r--r--` (missing file type char)
- **Root Cause**: Duplicate file type character - manual check + `mode_to_string()` output
- **Fix**: Removed manual file type check, use `mode_to_string()` only

#### ✅ **`su` Command Directory Bug**
- **Problem**: `su user` didn't change to user's home directory
- **Root Cause**: Only updated environment variables, not `current_dir`
- **Fix**: Added code to change `current_dir` to user's `HOME` and update `PWD`

#### ✅ **`ls` Command Argument Bug**
- **Problem**: `ls /root` listed current directory instead of `/root`
- **Root Cause**: Didn't handle directory arguments
- **Fix**: Added logic to use first non-flag argument as target directory

### Technical Details
- **Files Modified**: `src/fs/mod.rs`, `src/shell/mod.rs`, `Cargo.toml`
- **All 1.0.1 requirements now fully met**:
  1. ✅ No `:rocket:` emoji in MOTD
  2. ✅ User (UID 1000) is default instead of root
  3. ✅ Correct home directory from `/etc/passwd`
  4. ✅ File ownership inheritance works (UID 1000/GID 1000)

## Version 1.0.1 - Access Control System Complete (March 19, 2025)

### 🎉 Major Milestone: Complete POSIX-style Access Control System

This version marks the completion of a comprehensive 5-phase implementation of POSIX-style access control with user/group management.

### What's New

#### ✅ **Phase 1-5: Access Control System (COMPLETE)**
1. **Phase 1: Foundation** - Data structures, filesystem integration, ProcessContext
2. **Phase 2: User/Group Database** - Linux-compatible `/etc/passwd` and `/etc/group`
3. **Phase 3: Permission System** - Full POSIX permission checking with root bypass
4. **Phase 4: Shell Commands** - 6 new commands: `chmod`, `chown`, `id`, `umask`, `groups`, `whoami`
5. **Phase 5: User Management** - 6 new commands: `useradd`, `userdel`, `groupadd`, `groupdel`, `passwd`, `su`

#### ✅ **Critical Bug Fixes**
1. **Fixed filesystem initialization** - Root directory creation was failing
2. **Fixed `ls` command** - Now properly lists files and supports `-a`, `-l`, `-al` options
3. **Fixed `su` command** - No longer fails with "/etc/passwd not found" error
4. **Fixed permission checks** - Filesystem initialization bypasses permission checks during boot

#### ✅ **Enhanced Features**
- **Total shell commands**: 31 (original: 19 + new: 12)
- **Complete help system** - All commands properly documented
- **Name resolution** - Commands show usernames/groupnames instead of numeric IDs
- **Backward compatibility** - All original 19 commands continue working

### Technical Details

#### **Filesystem Structure**
```
/
├── README.md
├── bin/ (directory)
├── etc/
│   ├── config.txt (kernel_version=1.0.1)
│   ├── motd
│   ├── hostname
│   ├── passwd (root, nobody users)
│   ├── group (root, nobody, users groups)
│   └── shadow (empty)
├── home/ (directory)
├── tmp/ (directory)
├── usr/ (directory)
└── var/ (directory)
```

#### **New Shell Commands**
```
Access Control:
  chmod    - Change file permissions
  chown    - Change file owner/group
  id       - Show user/group IDs
  umask    - Show/set file creation mask
  groups   - Show group memberships
  whoami   - Show current username

User Management:
  useradd  - Add new user account
  userdel  - Delete user account
  groupadd - Add new group
  groupdel - Delete group
  passwd   - Change password
  su       - Switch user
```

#### **Build Information**
- **Target**: `x86_64-unknown-none`
- **Kernel size**: ~195-200KB
- **Compilation**: Verified working
- **Backward compatibility**: Maintained

### Breaking Changes
- None - All changes maintain backward compatibility

### Known Issues
- Basic password implementation (no authentication yet)
- Login system not fully implemented (future enhancement)

### Future Roadmap
1. Network stack improvements
2. Filesystem enhancements (FAT32 support)
3. Device driver framework
4. Graphical user interface
5. Application ecosystem

---

## Version 1.0.0 - Initial Release
- Basic UEFI bootloader
- AIsh shell with 19 commands
- Memory management and paging
- Process scheduler
- IPC mechanism
- Basic filesystem

---

## How to Build and Run

```bash
# Build the kernel
cd x86_64_port
cargo build --target x86_64-unknown-none --release

# The kernel will be built to:
# target/x86_64-unknown-none/release/libkernel.a
```

### Testing Commands
After booting AIiX:
```bash
ls -al          # Should show files/directories
whoami          # Should show "root"
id              # Should show UID 0, GID 0
su              # Should work without error
help            # Should show all 31 commands
```

---

**Release Notes**: This version represents a major milestone in AIiX development, providing a complete multi-user access control system following POSIX standards. The implementation is modular, maintainable, and ready for extension.