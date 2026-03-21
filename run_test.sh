#!/bin/bash
# Simple test script to run AIiX microkernel OS in QEMU

set -e

echo "=== AIiX Microkernel OS Test ==="
echo ""

# Check for QEMU
if ! command -v qemu-system-aarch64 &> /dev/null && ! command -v qemu-system-arm &> /dev/null; then
    echo "ERROR: QEMU not found!"
    echo "Install with one of:"
    echo "  Ubuntu/Debian: sudo apt install qemu-system-arm"
    echo "  Fedora: sudo dnf install qemu-system-aarch64"
    echo "  Arch: sudo pacman -S qemu-system-aarch64"
    exit 1
fi

# Use aarch64 if available, otherwise arm
if command -v qemu-system-aarch64 &> /dev/null; then
    QEMU="qemu-system-aarch64"
else
    QEMU="qemu-system-arm"
    echo "NOTE: Using qemu-system-arm (limited features)"
fi

# Build the system
echo "1. Building system..."
if ! cargo build --target aarch64-unknown-none --release 2>&1 | tail -5; then
    echo "ERROR: Build failed!"
    exit 1
fi

echo "2. Creating disk image..."
if [ -f "tools/mkbootimg.py" ]; then
    # Build minimal userspace if needed
    for dir in userspace/init userspace/shell; do
        if [ -d "$dir" ]; then
            (cd "$dir" && cargo build --target aarch64-unknown-none --release 2>/dev/null || true)
        fi
    done
    
    # Create disk image with available binaries
    KERNEL="target/aarch64-unknown-none/release/kernel"
    INIT="userspace/init/target/aarch64-unknown-none/release/init"
    SHELL="userspace/shell/target/aarch64-unknown-none/release/shell"
    
    FILES=("$KERNEL")
    [ -f "$INIT" ] && FILES+=("$INIT")
    [ -f "$SHELL" ] && FILES+=("$SHELL")
    
    python3 tools/mkbootimg.py "${FILES[@]}" aiix.img 64 2>/dev/null || true
fi

echo "3. Starting QEMU..."
echo "   Press Ctrl+A then X to exit"
echo "   Serial console output will appear below"
echo "=============================================="

# Try different machine types
MACHINES=("virt" "raspi3" "raspi4b" "vexpress-a15")

for MACHINE in "${MACHINES[@]}"; do
    echo ""
    echo "Trying machine type: $MACHINE"
    echo "--------------------------------"
    
    if [ -f "aiix.img" ]; then
        # Run with disk image
        $QEMU -machine "$MACHINE" -cpu cortex-a72 -smp 4 -m 2G \
            -drive file=aiix.img,format=raw,if=none,id=drive0 \
            -device virtio-blk-device,drive=drive0 \
            -serial mon:stdio -nographic -no-reboot 2>&1 | head -50
    else
        # Run kernel directly
        $QEMU -machine "$MACHINE" -cpu cortex-a72 -smp 4 -m 2G \
            -kernel target/aarch64-unknown-none/release/kernel \
            -serial mon:stdio -nographic -no-reboot 2>&1 | head -50
    fi
    
    echo ""
    read -p "Try another machine type? (y/N): " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        break
    fi
done

echo ""
echo "=== Test Complete ==="
echo ""
echo "If you saw kernel boot messages, the test was successful!"
echo ""
echo "For more testing options:"
echo "  make run      - Run with Makefile configuration"
echo "  make debug    - Run with GDB stub (port 1234)"
echo "  make test     - Run integration tests"
echo ""
echo "To test on real Raspberry Pi 4 hardware:"
echo "  1. sudo ./tools/prepare_sdcard.sh /dev/sdX"
echo "  2. Insert SD card into Raspberry Pi 4"
echo "  3. Connect serial console (115200 baud)"
echo "  4. Power on"