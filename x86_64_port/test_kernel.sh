#!/bin/bash
# Test the AIiX x86_64 kernel in QEMU

set -e

echo "=== Testing AIiX x86_64 Kernel ==="
echo "Kernel: build/kernel.bin"
echo "Size: $(stat -c%s build/kernel.bin) bytes"

# Check if kernel exists
if [ ! -f "build/kernel.bin" ]; then
    echo "Error: Kernel binary not found. Run ./build_proper.sh first."
    exit 1
fi

echo ""
echo "Starting QEMU..."
echo "The kernel should print messages to the serial console."
echo "Press Ctrl+A then X to exit QEMU"
echo ""

# Run QEMU with the kernel
# Using -kernel for direct multiboot2 loading
# -serial stdio: Redirect serial output to console
# -display none: No graphical display
# -no-reboot: Exit on shutdown
# -m 512M: 512MB RAM

qemu-system-x86_64 \
    -kernel build/kernel.bin \
    -serial stdio \
    -display none \
    -no-reboot \
    -m 512M \
    -cpu qemu64 \
    -machine pc \
    -device isa-debug-exit,iobase=0xf4,iosize=0x04