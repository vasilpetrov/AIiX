# Quick Demo Script Improvements

## Problem
The original `quick_demo.sh` had several issues:
1. **No version verification** - Could run old cached binaries showing wrong version
2. **No error handling** - Build failures weren't properly detected
3. **No dependency checks** - Missing tools caused confusing errors
4. **No cleanup option** - Cached builds could cause version mismatches
5. **QEMU hanging** - No timeout protection for hanging instances

## Solution: Improved `quick_demo.sh`

### ✅ New Features

#### 1. **Version Verification**
```bash
./quick_demo.sh --verify-only
```
- Extracts version string from kernel binary
- Compares with expected version (1.0.8)
- Shows clear error if mismatch detected
- Prevents running wrong version

#### 2. **Clean Build Option**
```bash
./quick_demo.sh --clean
```
- Cleans all build artifacts
- Forces fresh rebuild
- Solves cached build issues

#### 3. **Dependency Checking**
- Checks for required tools: `cargo`, `nasm`, `ld`, `objcopy`, `mkfs.fat`, `mmd`, `mcopy`, `qemu-system-x86_64`
- Checks for OVMF firmware
- Shows clear installation instructions if missing

#### 4. **Error Handling**
- Exit on build failures with clear error messages
- Timeout protection for QEMU (30 seconds)
- Graceful handling of unexpected exits

#### 5. **Colored Output**
- **Blue**: Information messages
- **Green**: Success messages  
- **Yellow**: Warnings
- **Red**: Errors
- Makes output easier to read

#### 6. **Safety Features**
- Auto-reboot mode limited to 5 cycles (prevents infinite loops)
- Clear exit instructions (Ctrl+A then X for QEMU, Ctrl+C for script)
- Version mismatch detection with helpful suggestions

### 🎯 Usage Examples

```bash
# Default: Auto-reboot mode (5 cycles max)
./quick_demo.sh

# Single boot mode (legacy behavior)
./quick_demo.sh --single-boot

# Clean rebuild and run
./quick_demo.sh --clean

# Just verify version without running
./quick_demo.sh --verify-only

# Clean rebuild and verify
./quick_demo.sh --clean --verify-only
```

### 🔧 Technical Implementation

#### Version Verification Logic
1. Builds kernel as normal
2. Extracts version string from `kernel.flat` using `strings` command
3. Parses version number (e.g., "1.0.9" from "AIiX v1.0.9")
4. Compares with `EXPECTED_VERSION="1.0.9"`
5. Shows success or clear error message

#### Build Process
1. **Dependency check** - Fail early if tools missing
2. **Optional clean** - Remove old builds if `--clean` flag
3. **Kernel build** - Build kernel library and flat binary
4. **UEFI bootloader** - Build bootloader and create disk image
5. **Version verification** - Check binary contains correct version
6. **QEMU execution** - Run with timeout protection

#### Error Recovery
- If version mismatch: Suggests using `--clean` flag
- If QEMU times out: Shows warning and stops auto-reboot loop
- If build fails: Shows error and exits immediately
- If dependencies missing: Shows installation instructions

### 📊 Benefits

1. **Prevents version confusion** - Always shows correct version
2. **Saves time** - Catches build issues early
3. **Better user experience** - Clear error messages and instructions
4. **More reliable** - Handles edge cases and failures gracefully
5. **Easier debugging** - Colored output and structured logging

### 🚀 Migration from Old Script

The improved script maintains backward compatibility:
- `./quick_demo.sh` - Same auto-reboot behavior (but with safety limits)
- `./quick_demo.sh --single-boot` - Same as old single boot mode
- Old script backed up as `quick_demo_original.sh`

### 🔍 Testing

Test script available:
```bash
./test_version_verification.sh
```

Tests:
1. Version verification
2. Clean build functionality  
3. Help display
4. Dependency checking (simulated)
5. Version mismatch detection