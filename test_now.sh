#!/bin/bash
# One-command test: Build and run AIiX in QEMU

echo "=== AIiX One-Command Test ==="
echo ""

# Step 1: Check for kernel
KERNEL="target/aarch64-unknown-none/release/kernel"
if [ ! -f "$KERNEL" ]; then
    echo "Building kernel..."
    cargo +nightly build -Z build-std=core,alloc --target aarch64-unknown-none --release 2>&1 | tail -20
fi

# Step 2: Find QEMU
QEMU=""
for cmd in qemu-system-aarch64 qemu-system-arm; do
    if command -v $cmd &> /dev/null; then
        QEMU=$cmd
        break
    fi
done

if [ -z "$QEMU" ]; then
    echo "ERROR: QEMU not found!"
    echo "On Ubuntu/Debian run: sudo apt install qemu-system-arm"
    echo "Then run this script again."
    exit 1
fi

echo "Using QEMU: $QEMU"
echo "Kernel: $KERNEL"
echo ""
echo "Starting QEMU (press Ctrl+A then X to exit)..."
echo "=============================================="

# Run QEMU with the most compatible settings
$QEMU \
    -machine virt \
    -cpu cortex-a57 \
    -m 512M \
    -kernel "$KERNEL" \
    -serial mon:stdio \
    -nographic \
    -no-reboot \
    -d guest_errors 2>&1

echo ""
echo "=============================================="
echo "Test complete!"
echo ""
echo "If you saw kernel boot messages, AIiX is working!"
echo "If not, check the output above for errors."