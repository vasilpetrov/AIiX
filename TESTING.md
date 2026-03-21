# Testing AIiX Microkernel OS

This document explains how to test the AIiX microkernel OS in various environments.

## Prerequisites

### 1. Install Dependencies

**Ubuntu/Debian:**
```bash
sudo apt update
sudo apt install -y build-essential qemu-system-arm qemu-system-aarch64 python3
```

**Fedora:**
```bash
sudo dnf install -y gcc make qemu-system-aarch64 python3
```

**Arch Linux:**
```bash
sudo pacman -S base-devel qemu-system-aarch64 python
```

**Rust Toolchain:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup install nightly
rustup default nightly
rustup target add aarch64-unknown-none
```

## Quick Start

### Option 1: Simple Test (Recommended)
```bash
# Just run the kernel in QEMU
./quick_test.sh
```

### Option 2: Full Test with Userspace
```bash
# Build everything and run in QEMU
./run_test.sh
```

### Option 3: Automated Setup
```bash
# Complete setup and test
./tools/setup_and_test.sh
```

## Testing Methods

### 1. QEMU Emulation

**Basic Kernel Test:**
```bash
cargo build --target aarch64-unknown-none --release
qemu-system-aarch64 -machine virt -cpu cortex-a57 -m 512M \
    -kernel target/aarch64-unknown-none/release/kernel \
    -serial mon:stdio -nographic
```

**With Disk Image:**
```bash
make run
```

**With GDB Debugging:**
```bash
make debug
# In another terminal: gdb-multiarch target/aarch64-unknown-none/release/kernel
# GDB commands: target remote :1234, break rust_start, continue
```

### 2. Raspberry Pi 4 Specific Testing

**QEMU with RPi4 Machine:**
```bash
./tools/run_qemu_rpi4.sh
```

**Hardware Support Tests:**
```bash
./tools/test_rpi4.sh
```

**HDMI Display Tests:**
```bash
./tools/test_hdmi.sh
```

### 3. Network Testing
```bash
make network-test
```

### 4. Integration Tests
```bash
make test
```

## Test Results Interpretation

### Successful Boot
You should see output like:
```
[INFO] AIiX Microkernel OS starting...
[INFO] ARM64 early initialization complete
[INFO] Memory manager initialized
[INFO] Process manager initialized
[INFO] Driver framework initialized
[INFO] Kernel initialized successfully
```

### Common Issues

1. **QEMU not found:**
   ```
   ERROR: QEMU not found!
   ```
   Solution: Install QEMU as shown in prerequisites.

2. **Build errors:**
   ```
   error: could not compile `kernel`
   ```
   Solution: Ensure Rust nightly is installed and set as default.

3. **Kernel panic:**
   ```
   PANIC at kernel/src/lib.rs:123
   ```
   Solution: Check serial console for more details, may indicate hardware compatibility issue.

4. **No output:**
   - Check that `-serial mon:stdio` is included in QEMU command
   - Try different machine types (virt, raspi3, vexpress-a15)
   - Increase QEMU memory with `-m 1G` or `-m 2G`

## Testing on Real Hardware

### Raspberry Pi 4 Setup

1. **Prepare SD Card:**
   ```bash
   # WARNING: This will erase the target device!
   sudo ./tools/prepare_sdcard.sh /dev/sdX
   ```

2. **Hardware Connections:**
   - Insert SD card into Raspberry Pi 4
   - Connect HDMI cable to monitor
   - Connect serial console to GPIO14/15 (115200 baud, 8N1)
   - Apply 5V USB-C power

3. **Expected Behavior:**
   - HDMI display shows dark gray background (if HDMI driver works)
   - Serial console shows boot messages
   - Shell starts if userspace is built

### Serial Console Setup

**USB-to-Serial Adapter:**
- Connect adapter to Raspberry Pi GPIO:
  - TX (adapter) → GPIO14 (RPi RX)
  - RX (adapter) → GPIO15 (RPi TX)
  - GND (adapter) → GND (RPi)

**Serial Terminal:**
```bash
# Linux
sudo apt install picocom
picocom -b 115200 /dev/ttyUSB0

# macOS
screen /dev/tty.usbserial 115200

# Windows
Use PuTTY or Tera Term with COM port and 115200 baud
```

## Advanced Testing

### Custom QEMU Configurations

**Test Different CPUs:**
```bash
qemu-system-aarch64 -machine virt -cpu cortex-a72 -m 2G -smp 4 ...
qemu-system-aarch64 -machine virt -cpu cortex-a53 -m 1G -smp 2 ...
```

**Test with Network:**
```bash
qemu-system-aarch64 -machine virt ... \
    -netdev user,id=net0 -device virtio-net-device,netdev=net0
```

**Test with Multiple Disks:**
```bash
qemu-system-aarch64 -machine virt ... \
    -drive file=disk1.img,format=raw,if=none,id=drive0 \
    -drive file=disk2.img,format=raw,if=none,id=drive1 \
    -device virtio-blk-device,drive=drive0 \
    -device virtio-blk-device,drive=drive1
```

### Performance Testing

**Measure Boot Time:**
```bash
time qemu-system-aarch64 ... 2>&1 | grep -i "boot\|initialized"
```

**Memory Usage:**
```bash
# Check kernel size
ls -lh target/aarch64-unknown-none/release/kernel
# Check disk image size
ls -lh aiix.img
```

## Troubleshooting

### QEMU Issues

**"Invalid machine type":**
- Try `-machine virt` instead of `-machine raspi4b`
- Update QEMU to version 6.0 or later

**"Kernel panic: No UART output":**
- The kernel may be expecting different UART address
- Check `kernel/src/arch/aarch64/mod.rs` for UART configuration

**"Failed to load kernel":**
- Ensure kernel is built for `aarch64-unknown-none`
- Check that kernel is not corrupted: `file target/aarch64-unknown-none/release/kernel`

### Build Issues

**"linker error: undefined reference":**
- Clean build: `cargo clean && cargo build --target aarch64-unknown-none --release`
- Check Rust version: `rustc --version` should show "nightly"

**"can't find crate for `core`":**
- Install build std: `cargo build -Z build-std=core,alloc --target aarch64-unknown-none`

### Hardware Issues

**No serial output on Raspberry Pi:**
- Check GPIO connections (TX↔RX are crossed)
- Verify baud rate (115200)
- Check if serial is enabled in config.txt

**HDMI not working:**
- Try different HDMI cable/port
- Increase `gpu_mem` in config.txt
- Enable `hdmi_safe=1` for compatibility mode

## Test Automation

### CI/CD Pipeline Example

```yaml
# GitHub Actions example
name: Test AIiX
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Install dependencies
        run: sudo apt update && sudo apt install -y qemu-system-arm
      - name: Setup Rust
        run: |
          rustup install nightly
          rustup default nightly
          rustup target add aarch64-unknown-none
      - name: Build and test
        run: |
          cargo build --target aarch64-unknown-none --release
          ./quick_test.sh
```

## Next Steps After Testing

1. **Review test output** for any warnings or errors
2. **Check hardware compatibility** if testing on real Raspberry Pi
3. **Run integration tests** with `make test`
4. **Test specific features** (network, storage, graphics)
5. **Report issues** with detailed test output

## Support

If you encounter issues:
1. Check this TESTING.md file
2. Review serial console output
3. Try different QEMU machine types
4. Check kernel source code for hardware-specific configurations
5. Create an issue with full test output