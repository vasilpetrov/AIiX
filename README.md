# AIiX: x86_64 Microkernel Operating System

A modern microkernel operating system written in Rust targeting x86_64 architecture with UEFI boot support.

## 🚀 Quick Start

### Build and Run
```bash
# Navigate to x86_64 port
cd x86_64_port

# Build the kernel
./build_kernel_flat.sh

# Run with QEMU (UEFI)
./run_qemu.sh
```

### Features
- **x86_64 UEFI Boot**: Modern bootloader support
- **Microkernel Design**: Minimal kernel with capability-based security
- **Full Shell**: 31 commands including grep, tail, wc, diff, sort, uniq
- **Access Control**: POSIX-style user/group permissions
- **Filesystem**: In-memory filesystem with test data
- **Serial Console**: COM1 serial port for debug output

## 📁 Project Structure

```
AIiX/
├── x86_64_port/          # Main x86_64 kernel implementation
│   ├── src/              # Kernel source code
│   │   ├── arch/x86_64/  # x86_64 architecture code
│   │   │   ├── boot.S    # UEFI boot assembly
│   │   │   ├── serial.rs # Serial port driver
│   │   │   ├── vga.rs    # VGA text mode driver
│   │   │   └── timer.rs  # PIT timer driver
│   │   ├── shell/        # Shell implementation (31 commands)
│   │   ├── fs/           # Filesystem (BTRFS + in-memory)
│   │   ├── access/       # Access control system
│   │   └── lib.rs        # Kernel main
│   ├── build_kernel_flat.sh  # Build script
│   └── run_qemu.sh       # QEMU run script
├── .git/                 # Version control
├── CHANGELOG.md         # Release history
├── GIT_WORKFLOW.md      # Development workflow
└── README_X86_64.md     # x86_64 specific documentation
```

## 🚀 Quick Start

```bash
# Run AIiX with auto-reboot (default)
./quick_demo.sh

# Run once and exit
./quick_demo.sh --single-boot

# Clean rebuild and verify version
./quick_demo.sh --clean --verify-only

# Show help
./quick_demo.sh --help
```

## 🎯 Current Status: v1.0.9 "Network on Steroids"

### ✅ Working Features
- **Boot**: UEFI bootloader with serial debug output
- **Shell**: Full-featured shell with 31 commands
- **Filesystem**: In-memory filesystem with test data
- **Access Control**: User/group permissions (root/user)
- **Serial I/O**: COM1 serial port communication
- **VGA Output**: Text mode console display
- **Timer**: PIT timer for basic timing

### 🔧 Recent Features (v1.0.9 "Network on Steroids")
- **Enhanced Network Stack**: DNS resolution, ARP support, ICMP/ping protocol
- **Socket Timeouts**: Non-blocking sockets and timeout support
- **DNS Resolver**: Hostname resolution with local cache
- **ARP Cache**: MAC address resolution and caching
- **Real ICMP Ping**: Actual ICMP echo request/response implementation
- **Network Testing**: Comprehensive `nettest` command with subcommands
- **Network Commands**: `arp`, enhanced `ping` with DNS, network diagnostics

## 🛠️ Development

### Git Workflow
```bash
# Start a new feature
./git-helpers.sh start-feature network-support

# Start a bug fix
./git-helpers.sh start-fix "issue-description"

# Show status
./git-helpers.sh status
```

### Branch Strategy
- **`master`**: Stable releases (tagged)
- **`develop`**: Integration branch
- **`feature/*`**: New features
- **`fix/*`**: Bug fixes
- **`release/*`**: Release preparation

### Building from Source
```bash
cd x86_64_port
cargo build --target x86_64-unknown-none
./build_kernel_flat.sh  # Creates kernel.flat for UEFI
```

## 📋 Shell Commands (31 total)

### File Operations
- `ls`, `cat`, `touch`, `rm`, `mkdir`, `rmdir`, `cp`, `mv`
- `find`, `grep`, `head`, `tail`, `wc`, `diff`, `sort`, `uniq`
- `tar`, `gzip`, `gunzip`, `cut`, `sed`

### System Information
- `pwd`, `cd`, `whoami`, `hostname`, `uname`, `date`
- `help`, `clear`, `exit`, `reboot`, `su`, `passwd`

### User Management
- `useradd`, `userdel`, `groupadd`, `groupdel`
- `chmod`, `chown`, `id`

## 🧪 Testing

The kernel includes pre-populated test files:
- `/README.md` - System documentation
- `/test_log.txt` - Sample logs for `tail`, `wc`
- `/sample_text.txt` - Patterns for `grep`
- `/file1.txt`, `/file2.txt` - Files for `diff`
- `/unsorted.txt` - Data for `sort`, `uniq`

Test commands after boot:
```bash
user@aiix:/home/user $ ls -al /
user@aiix:/home/user $ grep ERROR /sample_text.txt
user@aiix:/home/user $ tail -5 /test_log.txt
user@aiix:/home/user $ diff /file1.txt /file2.txt
```

## 🔧 Technical Details

### Architecture
- **CPU**: x86_64 (64-bit)
- **Boot**: UEFI with flat binary kernel
- **Memory**: Paging with 4-level page tables
- **Console**: Serial (COM1) + VGA text mode
- **Filesystem**: In-memory with BTRFS structures

### Dependencies
- **Rust**: Nightly toolchain
- **Target**: `x86_64-unknown-none`
- **Assembler**: NASM for boot code
- **Emulator**: QEMU with OVMF (UEFI)

### Build Output
- **Kernel Size**: ~437KB (kernel.flat)
- **Boot Method**: UEFI direct boot
- **Serial Port**: COM1 (0x3F8) for debug

## 📚 Documentation

- `CHANGELOG.md` - Version history and changes
- `GIT_WORKFLOW.md` - Development workflow
- `README_X86_64.md` - x86_64 specific details
- `MILESTONE_1.0.6_LS_FIX.md` - Latest fixes documentation
- Source code includes Rustdoc comments

## 🚧 Roadmap

### Next Features
- Network driver support
- Disk-based filesystem
- Process scheduler improvements
- Additional shell commands
- GUI framework (optional)

### Known Issues
- File size field not initialized (uses data.len() workaround)
- Some advanced command options not fully implemented
- Test files in root directory (intentional for demo)

## 📄 License

MIT License - see LICENSE file for details.

## 🙏 Acknowledgments

- Rust Embedded Working Group for hardware abstraction patterns
- UEFI specification and OVMF project
- QEMU emulator for testing
- All open source projects that inspired this work