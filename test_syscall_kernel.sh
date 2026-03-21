#!/bin/bash

set -e

echo "Building syscall kernel..."
cd kernel_with_syscalls

# Build the kernel
cargo build --target aarch64-unknown-none --release

echo "Testing in QEMU (3 seconds)..."
timeout 3 qemu-system-aarch64 -machine virt -cpu cortex-a57 -nographic -serial mon:stdio -m 512M -kernel target/aarch64-unknown-none/release/libkernel.a 2>&1 || true

echo "Test complete!"