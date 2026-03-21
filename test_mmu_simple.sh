#!/bin/bash

set -e

echo "Building MMU kernel..."
cd kernel_with_mmu

# Build the kernel
cargo build --target aarch64-unknown-none --release

echo "Testing in QEMU with minimal output..."
echo "If kernel crashes early, we might not see any output"
echo ""

# Run with shorter timeout and capture any output
timeout 2 qemu-system-aarch64 \
  -machine virt \
  -cpu cortex-a57 \
  -nographic \
  -serial mon:stdio \
  -m 128M \
  -kernel target/aarch64-unknown-none/release/libkernel.a 2>&1 | head -30

echo ""
echo "Test complete!"