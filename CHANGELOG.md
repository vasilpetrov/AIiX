# Changelog

All notable changes to AIiX will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.2] - 2025-03-20

### Fixed
- Path normalization bug - `normalize_path()` now correctly handles `..` at beginning of paths
- File type display in `ls -l` - removed duplicate file type character (was showing `--rw-r--r--`)
- `su` command - now changes to user's home directory after switching users
- `ls` command - now properly handles directory arguments (e.g., `ls /root` lists `/root` not current dir)
- File ownership inheritance - files created by user now correctly have UID 1000/GID 1000

### Changed
- Updated kernel version to 1.0.2 in `/etc/version` and `Cargo.toml`
- MOTD and welcome messages updated to v1.0.2
- `uname -r` now reports 1.0.2 instead of 1.0.0

### Technical Details
- All requirements from 1.0.1 fix request are now fully met
- Files appear only in correct directories (no more duplicates in `/` and `/root`)
- User (UID 1000) is now default instead of root
- Proper home directory handling from `/etc/passwd`

## [1.0.1] - 2025-03-19

### Added
- Complete POSIX-style access control system (5 phases)
- 12 new shell commands for access control and user management
- User/group database with Linux-compatible `/etc/passwd` and `/etc/group` files
- Permission checking with root bypass (POSIX compliant)
- Name resolution (UID/GID to username/groupname)

### Fixed
- Filesystem initialization - root directory creation was failing
- `ls` command - now properly lists files and supports `-a`, `-l`, `-al` options
- `su` command - no longer fails with "/etc/passwd not found" error
- `list_directory` logic - was showing files from subdirectories incorrectly
- Permission checks during filesystem initialization

### Changed
- Updated kernel version to 1.0.1 in `/etc/config.txt`
- Enhanced help system with all 31 commands properly documented
- Improved filesystem structure with default directories and files

### Technical Details
- Total shell commands: 31 (19 original + 12 new)
- Kernel size: ~195-200KB
- Target: `x86_64-unknown-none`
- Backward compatibility: Maintained

## [1.0.0] - Initial Release
- Basic UEFI bootloader
- AIsh shell with 19 commands
- Memory management and paging
- Process scheduler
- IPC mechanism
- Basic filesystem