#!/bin/bash
# Run AIiX x86_64 kernel in QEMU

set -e

echo "=== AIiX x86_64 Kernel Test ==="
echo "Kernel: target/x86_64-unknown-none/release/kernel.flat"
echo "Size: $(stat -c%s target/x86_64-unknown-none/release/kernel.flat) bytes"

# Check if kernel exists
if [ ! -f "target/x86_64-unknown-none/release/kernel.flat" ]; then
    echo "Error: Kernel binary not found. Run ./build_kernel_flat.sh first."
    exit 1
fi

echo ""
echo "Starting QEMU with kernel..."
echo "Press Ctrl+A then X to exit QEMU"
echo ""

# Run QEMU with the kernel directly
# Using -kernel option for multiboot2 kernels
# -serial stdio: Redirect serial output to console
# -display none: No graphical display (text only)
# -no-reboot: Exit on shutdown instead of rebooting
# -d guest_errors: Log guest errors

qemu-system-x86_64 \
    -kernel target/x86_64-unknown-none/release/kernel.flat \
    -serial stdio \
    -display none \
    -no-reboot \
    -d guest_errors \
    -m 512M \
    -cpu qemu64 \
    -machine q35 \
    -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
    "$@"