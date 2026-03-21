# AIiX x86_64 UEFI Operating System

## 🚀 Modern x86_64 OS with Professional Shell

**AIiX** is a modern microkernel operating system originally built for ARM64 Raspberry Pi 4, now **fully ported to x86_64 with UEFI boot support**. The system features a **professional bash-like shell** with **20 commands, tab completion, filesystem, environment variables, and system management**.

## 📊 System Overview

### ✅ **Completed Features:**
- **UEFI Bootloader**: Modern 64-bit boot (no legacy BIOS)
- **x86_64 Kernel**: Full port from ARM64 with memory management
- **Enhanced AIsh Shell**: 20 commands with real keyboard input
- **Tab Completion**: Single/double tab with command matching
- **In-Memory Filesystem**: Directories and file operations
- **Environment Variables**: USER, HOME, PATH, PWD, HOSTNAME, etc.
- **System Management**: `reboot` and `hostname` commands
- **Auto-Reboot**: Default in all demo scripts

### 🏗️ **Architecture:**
```
┌─────────────────────────────────────────────┐
│            AIiX x86_64 UEFI OS              │
├─────────────────────────────────────────────┤
│  Enhanced AIsh Shell (20 commands)          │
│  • Tab completion • Filesystem • Env vars   │
├─────────────────────────────────────────────┤
│  x86_64 Microkernel                         │
│  • Memory management • Process scheduler    │
│  • IPC system • Heap allocator              │
├─────────────────────────────────────────────┤
│  UEFI Bootloader                            │
│  • 64-bit direct boot • No mode switching   │
└─────────────────────────────────────────────┘
```

## 📋 **20 Available Commands**

| Command | Description | Example |
|---------|-------------|---------|
| `help` | Show all commands | `help` |
| `echo` | Print text | `echo Hello AIiX` |
| `clear` | Clear screen | `clear` |
| `ls` | List files | `ls` |
| `pwd` | Show current directory | `pwd` |
| `cd` | Change directory | `cd /usr` |
| `history` | Show command history | `history` |
| `date` | Show date/time | `date` |
| `whoami` | Show current user | `whoami` |
| `uname` | Show system info | `uname -a` |
| `cat` | Display file contents | `cat README.md` |
| `mkdir` | Create directory | `mkdir test` |
| `rm` | Remove file | `rm test.txt` |
| `touch` | Create empty file | `touch file.txt` |
| `env` | Show environment | `env` |
| `export` | Set environment | `export PATH=/bin` |
| `ping` | Test network (simulated) | `ping` |
| `reboot` | Restart system | `reboot` |
| `hostname` | Get/set hostname | `hostname myserver` |
| `exit` | Exit shell | `exit` |

## 🆕 **Hostname Feature (New!)**

### **Professional Hostname Management:**
- **Storage**: Hostname stored in `/etc/hostname` file
- **Persistence**: Survives across reboots
- **Command**: `hostname` to get/set hostname
- **Integration**: Shell prompt updates automatically
- **System Info**: `uname -a` shows correct hostname

### **Usage:**
```bash
hostname            # Show current hostname (default: "aiix")
hostname myserver   # Change hostname to "myserver"
# Shell prompt updates: [root@myserver /]#
```

## 🎮 **Demo Scripts**

### **Quick Start:**
```bash
./quick_demo.sh          # Quick demo with auto-reboot (default)
./demo_for_friends.sh    # Friend-friendly presentation
./show_off.sh           # Impressive feature showcase
./aiix_complete_demo.sh # Complete system demo
./final_demo.sh         # Final comprehensive demo
```

### **Feature Testing:**
```bash
./test_hostname_feature.sh    # Test hostname functionality
./test_tab_completion.sh      # Test tab completion
./test_reboot_final.sh        # Test reboot command
./test_kernel_panic.sh        # Test stability
./test_heap_fix.sh           # Test memory allocation
```

### **New Demo:**
```bash
./demo_20_commands.sh        # Showcase all 20 commands
```

## 🛠️ **Build and Run**

### **1. Build the Kernel:**
```bash
cd x86_64_port
./build_kernel_flat.sh
```
**Output**: `target/x86_64-unknown-none/release/kernel.flat` (166KB)

### **2. Build UEFI Bootloader:**
```bash
cd ../uefi_direct_boot
cargo build --release
./create_disk_simple.sh
```
**Output**: `uefi_boot.img` (bootable disk image)

### **3. Run in QEMU:**
```bash
qemu-system-x86_64 \
  -bios /usr/share/ovmf/OVMF.fd \
  -drive format=raw,file=uefi_boot.img \
  -serial mon:stdio \
  -nographic \
  -device isa-debug-exit,iobase=0x501,iosize=0x4 \
  -no-reboot
```

## 📁 **Filesystem Structure**

```
/
├── README.md          # System documentation
├── bin/               # Binary directory
├── etc/
│   ├── config.txt    # Configuration file
│   ├── motd          # Message of the day
│   └── hostname      # System hostname (NEW!)
├── home/             # User home directories
├── tmp/              # Temporary files
├── usr/              # User programs
└── var/              # Variable data
```

## 🔧 **Technical Implementation**

### **Key Components:**
- **`src/fs/mod.rs`**: Filesystem with `/etc/hostname` file
- **`src/shell/mod.rs`**: Enhanced shell with 20 commands
- **`src/arch/x86_64/`**: x86_64 architecture code
- **`uefi_direct_boot/`**: UEFI bootloader

### **Hostname Implementation:**
```rust
// Read hostname from file
fn read_hostname_from_file() -> String {
    // Reads from /etc/hostname, defaults to "aiix"
}

// Write hostname to file  
fn write_hostname_to_file(hostname: &str) {
    // Saves to /etc/hostname for persistence
}

// Shell command
fn cmd_hostname(args: &[String]) {
    // Get: hostname
    // Set: hostname newname
}
```

## 🎯 **Feature Highlights**

### **1. Tab Completion:**
- **Single Tab**: Auto-completes commands
- **Double Tab**: Shows all matching commands
- **Empty line + Double Tab**: Shows ALL 20 commands

### **2. Auto-Reboot (Default):**
- Type `reboot` to see system restart
- QEMU exits and restarts automatically
- Simulates real hardware reboot
- All demo scripts default to auto-reboot mode

### **3. Professional Shell:**
- Real keyboard input (not simulated)
- Command history (100 commands)
- Environment variables
- Filesystem operations
- System management commands

### **4. Modern Boot:**
- UEFI 64-bit boot (no legacy mode switching)
- Direct kernel loading at 1MB
- Clean architecture separation

## 📊 **System Specifications**

- **Architecture**: x86_64 (64-bit)
- **Boot Method**: UEFI direct boot
- **Kernel Size**: 166,336 bytes
- **Shell Commands**: 20 total
- **Memory**: 512MB in QEMU
- **Filesystem**: In-memory with directories
- **Input/Output**: Serial console

## 🐛 **Bug Fixes Included**

- **Heap allocator stability**: Fixed kernel panic after reboot
- **Tab completion memory**: Fixed allocation issues
- **Serial port initialization**: Works after multiple reboots
- **Hostname consistency**: `aiix` not `aix` (pronunciation vs written)

## 🚀 **Getting Started**

### **Quick Test:**
```bash
# Build and run quick demo
cd x86_64_port && ./build_kernel_flat.sh
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/
cd ../uefi_direct_boot && cargo build --release
./create_disk_simple.sh
./run_qemu_simple.sh
```

### **In QEMU, try:**
```bash
help                    # See all 20 commands
hostname                # Show current hostname
hostname myserver       # Change hostname
ls                      # List files
uname -a                # System info
reboot                  # Restart system (auto-reboot)
```

## 📚 **Documentation**

- **`HOWTO.md`**: Complete guide to what we built
- **`UPDATE_SUMMARY.md`**: Enhancement summary
- **`COMPLETION_SUMMARY.md`**: Tab completion implementation
- **`HOSTNAME_FEATURE_SUMMARY.md`**: Hostname system details
- **`README_AUTO_REBOOT.md`**: Auto-reboot feature guide
- **`plan.md`**: Project planning and architecture

## 🎉 **Ready for Demonstration**

The AIiX x86_64 UEFI operating system is now a **complete, professional system** with:

✅ **20 professional shell commands**  
✅ **Hostname management with persistence**  
✅ **Tab completion and real keyboard input**  
✅ **Filesystem and environment variables**  
✅ **System management (reboot, hostname)**  
✅ **Modern UEFI boot on x86_64**  
✅ **Auto-reboot in all demo scripts**  
✅ **Ready for testing and demonstration**

**Try it now with `./quick_demo.sh`!** 🚀