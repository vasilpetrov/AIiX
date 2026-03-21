#!/bin/bash
# Test the AIiX x86_64 kernel in QEMU with VGA display

set -e

echo "=== Testing AIiX x86_64 Kernel (VGA) ==="
echo "Kernel: build/kernel.bin"
echo "Size: $(stat -c%s build/kernel.bin) bytes"

# Check if kernel exists
if [ ! -f "build/kernel.bin" ]; then
    echo "Error: Kernel binary not found. Run ./build_proper.sh first."
    exit 1
fi

echo ""
echo "Starting QEMU with VGA display..."
echo "A QEMU window should open showing kernel output."
echo "Close the window or press Ctrl+A then X in terminal to exit."
echo ""

# Run QEMU with VGA display
# -kernel: Load kernel directly
# -serial stdio: Also capture serial output
# -vga std: Standard VGA display
# -m 512M: 512MB RAM

qemu-system-x86_64 \
    -kernel build/kernel.bin \
    -serial stdio \
    -vga std \
    -m 512M \
    -cpu qemu64 \
    -machine pc \
    -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
    -no-reboot