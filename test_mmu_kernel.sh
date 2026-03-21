#!/bin/bash

set -e

echo "Building MMU kernel..."
cd kernel_with_mmu

# Build the kernel
cargo build --target aarch64-unknown-none --release

echo "Testing in QEMU (5 seconds)..."
echo "=== Expected output (if MMU works) ==="
echo "1. 'MMU enabled successfully!'"
echo "2. 'Testing UART output...'"
echo "3. 'Hello from AIiX kernel with MMU!'"
echo "4. 'Kernel version: 0.1.0'"
echo "5. '[write: fd=1, size=16, ptr=0x1234]'"
echo "6. 'UART test completed successfully!'"
echo "======================================"
echo ""
echo "Note: If MMU doesn't work, we'll see timeout with no output"
echo ""

timeout 5 qemu-system-aarch64 -machine virt -cpu cortex-a57 -nographic -serial mon:stdio -m 512M -kernel target/aarch64-unknown-none/release/libkernel.a 2>&1 | grep -v "^$" || true

echo ""
echo "Test complete!"