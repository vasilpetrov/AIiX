# HOWTO: What We Built - AIiX x86_64 UEFI Port with Enhanced AIsh Shell

## 🎯 Simple Explanation

We took an existing operating system kernel (AIiX) that was originally built for **ARM64 Raspberry Pi 4** and successfully **ported it to x86_64 computers** with **UEFI boot support**. Then we built an **enhanced bash-like shell** called **AIsh** (AIiX Shell) with **20 commands, a filesystem, and environment variables** so you can interact with a complete system.

## 📖 In Plain English

### What is AIiX?
AIiX is a **microkernel operating system** written in Rust. Originally it only worked on Raspberry Pi 4 (ARM64 architecture). We made it work on regular x86_64 computers (like your laptop or desktop).

### What Problem Did We Solve?
Most x86_64 operating systems use an old boot method called "multiboot2" which has a problem: it starts in 32-bit mode and has to switch to 64-bit mode. This switching can cause issues.

**Our solution:** We made AIiX boot directly in **64-bit mode** using **UEFI** (the modern boot system used by Windows, macOS, and Linux).

### What Did We Build?

#### 1. **UEFI Bootloader** (`uefi_direct_boot/`)
- A small program that runs when the computer starts
- Loads the AIiX kernel into memory at the right location (1MB)
- Switches from UEFI mode to kernel mode
- Output: `aix-uefi-boot.efi` (the bootloader file)

#### 2. **x86_64 Kernel Port** (`x86_64_port/`)
- Modified the AIiX kernel to work on x86_64 processors
- Added 64-bit assembly code for UEFI entry point
- Updated memory management for x86_64
- Added console system for UEFI environment
- Added in-memory filesystem
- Output: `kernel.flat` (the kernel binary)

#### 3. **Enhanced AIsh Shell** (`x86_64_port/src/shell/`)
- A command-line interface (like bash in Linux)
- **Real keyboard input** (not simulated)
- **20 useful commands**:
  - `help` - Show available commands
  - `echo` - Print text
  - `clear` - Clear screen
  - `ls` - List files (real filesystem)
  - `pwd` - Show current directory
  - `cd` - Change directory
  - `history` - Show command history (100 command limit)
  - `date` - Show date/time
  - `whoami` - Show current user (always "root")
  - `uname` - Show system info (kernel version, architecture)
  - `cat` - Display file contents
  - `mkdir` - Create directory
  - `rm` - Remove file
  - `touch` - Create empty file
  - `env` - Display/set environment variables
  - `export` - Set environment variables
  - `ping` - Test network connectivity (simulated)
  - `reboot` - Restart the system
  - `hostname` - Get/set system hostname
  - `exit` - Exit shell
- **Environment variables** (USER, HOME, PATH, PWD, etc.)
- **Filesystem operations** with real in-memory filesystem

## 🚀 How It Works (Step by Step)

1. **Computer starts** → UEFI firmware runs
2. **UEFI loads our bootloader** (`BOOTX64.EFI`)
3. **Bootloader allocates memory** at 1MB address
4. **Bootloader copies kernel** to that memory
5. **Bootloader jumps to kernel** in 64-bit mode
6. **Kernel initializes**:
   - Serial port for input/output
   - Memory paging
   - Heap allocator
   - Scheduler
   - IPC system
   - Filesystem
7. **Kernel starts enhanced AIsh shell**
8. **You can type commands** in the shell! (real keyboard input)
9. **Shell provides** 20 commands, filesystem, environment variables

## 🧪 What You Can Test

### Test Command Sequence:
When you run the system, you can type commands (real keyboard input):
```
help                    # Show all 20 commands
echo Hello AIiX!        # Print message
clear                   # Clear screen
ls                      # List files/directories (real filesystem)
pwd                     # Show current directory (/)
cd usr                  # Change to /usr directory
pwd                     # Show /usr
cd ..                   # Go back to parent directory
pwd                     # Show / again
history                 # Show command history (100 command limit)
date                    # Show date/time
whoami                  # Show user (root)
uname                   # Show system info
uname -a                # Show all system info
uname -s                # Show kernel name (AIiX)
uname -r                # Show kernel version (1.0.2)
AIiX aiix 1.0.2 x86_64 AIiX #1 UEFI
- **1.0.2** - Kernel version
- **x86_64** - Architecture
- **AIiX** - Operating system
- **#1 UEFI** - Build info (first build, UEFI boot)

## 🔧 Technical Details Made Simple

### Why UEFI Instead of Multiboot2?
- **Multiboot2**: Starts in 32-bit → switches to 64-bit (problematic)
- **UEFI**: Starts directly in 64-bit (cleaner, more reliable)

### Key Files We Created/Modified:
- `uefi_boot.asm` - 64-bit assembly entry point for UEFI
- `load_real_kernel.rs` - UEFI bootloader that loads AIiX
- `shell/mod.rs` - Enhanced AIsh shell with 20 commands
- `console.rs` - Console abstraction for UEFI environment
- `fs/mod.rs` - In-memory filesystem
- `create_disk_simple.sh` - Script to create bootable UEFI disk
- `build_kernel_flat.sh` - Script to build kernel as flat binary

### Build Process:
1. Build kernel → `kernel.flat`
2. Build bootloader → `aix-uefi-boot.efi`
3. Create disk image → `uefi_boot.img`
4. Test with QEMU

## 🎮 Try It Yourself!

### Quick Test (if you have QEMU installed):
```bash
# Go to the UEFI bootloader directory
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Run with QEMU (opens in terminal)
qemu-system-x86_64 -bios /usr/share/ovmf/OVMF.fd -drive format=raw,file=uefi_boot.img -net none -serial mon:stdio -nographic
```

### What You'll See:
1. UEFI boot messages
2. "=== AIiX UEFI Direct Boot ==="
3. Kernel loading messages
4. Kernel initialization (paging, heap, scheduler, IPC, filesystem)
5. "=== AIsh - AIiX Shell ==="
6. Prompt: `[root@aiix /]#`
7. **You can type commands** (real keyboard input via serial)
8. Try the 18 available commands
9. Shell exits when you type `exit`, system halts

## 🏆 What We Achieved

### Major Milestones:
1. ✅ **Port from ARM64 to x86_64** - Made kernel work on different CPU architecture
2. ✅ **UEFI Boot Support** - Modern boot method instead of legacy BIOS
3. ✅ **64-bit Direct Boot** - No 32-bit transition issues
4. ✅ **Enhanced Shell** - 20 commands with real keyboard input
5. ✅ **Filesystem** - In-memory filesystem with files and directories
6. ✅ **Environment Variables** - Shell environment support
7. ✅ **Complete System** - Boot → Kernel → Shell (with filesystem) → Exit

### Why This Matters:
- **Demonstrates portability** - Same OS works on ARM and x86
- **Shows modern boot methods** - UEFI is the future
- **Provides rich user interface** - 18-command shell with filesystem
- **Real interaction** - Not simulated, actual keyboard input
- **Educational value** - Shows complete OS with shell and filesystem

## 📚 Learn More

### If You Want to Understand Deeper:
1. **UEFI vs BIOS** - UEFI is the modern replacement for BIOS
2. **x86_64 vs ARM64** - Different CPU architectures (Intel/AMD vs Apple/Raspberry Pi)
3. **Microkernel vs Monolithic** - AIiX is a microkernel (drivers run in userspace)
4. **Boot Process** - How computers start from power-on to OS

### Key Concepts:
- **Bootloader** - First program that runs, loads the OS
- **Kernel** - Core of the OS, manages hardware and processes
- **Shell** - User interface to interact with the OS (20 commands)
- **Filesystem** - Organization of files and directories
- **Environment Variables** - Configuration settings for the shell
- **UEFI** - Unified Extensible Firmware Interface (modern boot system)
- **x86_64** - 64-bit version of x86 architecture (Intel/AMD CPUs)

## 🎉 Conclusion

We successfully:
- **Ported** AIiX from ARM64 to x86_64
- **Implemented** UEFI boot support
- **Created** an enhanced shell (AIsh) with 20 commands
- **Added** real keyboard input (not simulated)
- **Built** an in-memory filesystem
- **Implemented** environment variables
- **Tested** everything works end-to-end

**The result:** A modern, UEFI-bootable x86_64 operating system with a **fully interactive shell** (20 commands, filesystem, environment) that you can actually use and interact with!

This project demonstrates that with the right approach, you can build a **complete operating system** from scratch that boots on modern hardware and provides a **rich, user-friendly interface** comparable to basic Unix shells.