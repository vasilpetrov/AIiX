# Changelog

All notable changes to AIiX will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.9] - 2026-03-22 "Network on Steroids"

### Added
- **DNS Resolution** - Hostname to IP address resolution with local cache
  - `DnsResolver` struct with common hosts pre-configured
  - Integrated into HTTP client and netcat commands
  - DNS test command: `nettest dns`
- **ARP Support** - MAC address discovery and caching
  - `ArpCache` struct with LRU caching and aging mechanism
  - Global ARP cache instance with initialization
  - ARP shell command: `arp` to view and manage cache
- **Real ICMP/Ping Protocol** - Actual ICMP echo request/response implementation
  - Uses smoltcp's raw ICMP socket API
  - Ping command now uses real network stack for ICMP
  - ICMP test command: `nettest icmp`
- **Socket Timeout & Non-blocking Support** - Advanced socket options
  - Timeout fields added to Socket struct (`recv_timeout`, `send_timeout`, `non_blocking`)
  - Socket option constants: `SO_RCVTIMEO`, `SO_SNDTIMEO`, `SO_NONBLOCK`, `O_NONBLOCK`
  - `set_sockopt()` and `get_sockopt()` updated for timeout/non-blocking
- **Enhanced Network Testing** - Comprehensive test suite
  - `nettest` command with subcommands: `arp`, `icmp`, `dns`
  - Helper method `format_mac()` for MAC address formatting
  - Updated help text with all available tests

### Fixed
- **ICMP Socket API Complexity** - Resolved smoltcp ICMP socket API differences
- **Borrowing Issues** - Fixed mutable borrow conflicts with sockets and interfaces
- **File Corruption Issues** - Cleaned up duplicate code sections in socket.rs and interface.rs
- **ARP Cache Structure** - Added `max_size()` getter method for shell interface
- **Build Errors** - Fixed compilation errors in ICMP implementation

### Changed
- **Version update** - All version references updated to 1.0.9 across codebase
- **Network Architecture** - Modular design with separate DNS and ARP modules
- **Ping Command** - Enhanced with DNS resolution for hostnames
- **Shell Commands** - Added `arp` command, enhanced `ping` and `nettest`

### Technical Details
- Network stack: Enhanced smoltcp with DNS and ARP integration
- DNS resolver: Local cache with common hosts, ready for external DNS servers
- ARP cache: Simple LRU with aging mechanism (entries age out after 100 units)
- ICMP implementation: Real echo requests with buffer writing API
- Socket options: Timeout values stored as milliseconds in `i32` format
- Build success: All components compile successfully with proper imports

## [1.0.8] - 2026-03-21

### Added
- **Network stack foundation** - Basic networking support with loopback interface
  - `lo` interface with IP 127.0.0.1/8
  - Loopback driver implementation using smoltcp
  - Network interface management system
- **New network commands** 
  - `ifconfig` - Display network interface configuration
  - `ping` - Enhanced with real network stack integration for loopback
- **Network initialization** - Graceful handling of PCI failures, always creates loopback interface

### Fixed
- **Network subsystem initialization** - Fixed "Network subsystem not initialized" error in ifconfig
- **Ping command simulation** - Updated to use real network stack when available
- **File corruption** - Fixed corrupted shell.rs file from previous network implementation attempts

### Changed
- **Version update** - All version references updated to 1.0.8 across codebase
- **Dependencies** - Added `byteorder` crate for ICMP timestamp encoding
- **Network architecture** - Unified token system for different driver types (Ethernet, Loopback)

### Technical Details
- Network stack: smoltcp with `medium-ip` and `socket-icmp` features
- Loopback interface: Always available, even without PCI devices
- Ping implementation: Real ICMP socket infrastructure ready (simulated responses for now)
- Build size: Kernel includes full network stack with minimal size increase

## [1.0.7] - 2026-03-21

### Fixed
- **Missing GNU coreutils commands** - Added 6 missing commands documented but not implemented
  - `uname` - Print system information with full option support (-a, -s, -n, -r, -v, -m, -p, -i, -o)
  - `date` - Print system date and time
  - `whoami` - Print effective user ID  
  - `clear` - Clear terminal screen with ANSI escape sequences
  - `history` - Display command history
  - `gunzip` - Alias for gzip compression
- **MOTD version mismatch** - Fixed MOTD showing "AIiX v1.0.5" instead of current version
- **Rust borrowing issues** - Fixed lifetime/borrowing errors in new command implementations

### Added
- **Complete GNU coreutils coverage** - 52 unique shell commands implemented (exceeds documented 31)
- **Stability improvements** - Clean rebuild process ensures version consistency
- **Enhanced system information** - `uname -a` now shows accurate kernel version and architecture

### Changed
- **Version consistency** - All version references updated to 1.0.7 across codebase
- **Kernel size** - Increased to 502,536 bytes with additional command implementations
- **Build process** - Clean rebuilds ensure filesystem updates are properly included

### Technical Details
- Total shell commands: 52 unique (+1 alias = 53 total)
- Build target: x86_64-unknown-none with UEFI boot
- Architecture: x86_64 only (ARM64 completely removed)
- Focus: Stability and completeness of core shell functionality

## [1.0.6] - 2025-03-21

### Fixed
- **Critical LS bug** - `ls` command was showing file contents instead of filenames
  - Fixed filename extraction to use `entry.name` instead of `entry.data`
  - Fixed sorting to use `a.name.cmp(&b.name)` instead of `a.data.cmp(&b.data)`
  - Fixed file size calculation to use `entry.data.len()` instead of uninitialized `entry.size`
- **Serial port I/O** - Restored inline assembly that was commented out due to cross-compilation issues
  - Fixed x86_64 assembly syntax for I/O port operations
  - Serial debug output now works (shows 'X' on boot)
- **Doom module cleanup** - Complete removal of Doom game integration
  - Removed `src/doom/` directory and all doom-related code
  - Removed doom-specific hardware drivers (keyboard.rs, vga_graphics.rs)

### Added
- **Version control system** - Git repository with proper branch strategy
  - `master` branch for stable releases
  - `develop` branch for integration
  - `feature/*`, `fix/*`, `release/*` branch naming convention
  - Git workflow documentation and helper scripts
- **Test files** - Pre-populated filesystem with sample data for command testing

### Changed
- **Kernel build** - Now 437,248 bytes with all fixes applied
- **Serial output** - Kernel boot messages visible through COM1 serial port
- **Filesystem** - Clean state without doom dependencies

### Technical Details
- All source code now under version control with comprehensive .gitignore
- Builds successfully for x86_64-unknown-none target
- UEFI boot working with serial console output
- Shell commands functional with proper filesystem interaction

## [1.0.5] - 2025-03-20

### Added
- **Complete AIiX system** - Initial Git commit with full functionality
- **x86_64 port** - UEFI boot support with serial and VGA console
- **Full shell** - 31 commands including grep, tail, wc, diff, sort, uniq
- **Access control** - User/group permissions with POSIX compliance
- **BTRFS filesystem** - Advanced filesystem implementation
- **Kernel infrastructure** - IPC, scheduler, syscalls, memory management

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