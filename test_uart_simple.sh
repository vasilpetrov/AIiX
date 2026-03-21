#!/bin/bash

set -e

echo "Building UART kernel..."
cd kernel_with_uart

# Build the kernel
cargo build --target aarch64-unknown-none --release

echo "Testing in QEMU with debug output..."
echo "Note: If UART doesn't work, we might see a data abort exception"
echo ""

# Run QEMU with more verbose output
timeout 3 qemu-system-aarch64 \
  -machine virt \
  -cpu cortex-a57 \
  -nographic \
  -serial mon:stdio \
  -m 512M \
  -kernel target/aarch64-unknown-none/release/libkernel.a \
  -d guest_errors,cpu_reset 2>&1 | head -50

echo ""
echo "Test complete!"