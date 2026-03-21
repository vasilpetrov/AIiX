#!/bin/bash

set -e

echo "Building UART kernel..."
cd kernel_with_uart

# Build the kernel
cargo build --target aarch64-unknown-none --release

echo "Testing in QEMU (5 seconds)..."
echo "=== Expected UART output ==="
echo "1. '=== AIiX Kernel with UART Support ==='"
echo "2. 'UART initialized successfully'"
echo "3. 'Testing UART output...'"
echo "4. 'Hello from AIiX kernel!'"
echo "5. 'Kernel version: 0.1.0'"
echo "6. '[write: fd=1, size=16, ptr=0x1234]'"
echo "7. 'UART test completed successfully!'"
echo "============================="
echo ""
echo "Starting QEMU..."

timeout 5 qemu-system-aarch64 -machine virt -cpu cortex-a57 -nographic -serial mon:stdio -m 512M -kernel target/aarch64-unknown-none/release/libkernel.a 2>&1 || true

echo "Test complete!"