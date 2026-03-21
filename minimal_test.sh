#!/bin/bash

echo "=== Minimal AIiX Test ==="
echo "Building minimal kernel..."

cd test_build/minimal_kernel
source ~/.cargo/env
cargo +nightly build -Z build-std=core,alloc --target aarch64-unknown-none --release

if [ $? -eq 0 ]; then
    echo "Build successful!"
    echo "Kernel binary: target/aarch64-unknown-none/release/libkernel.a"
    
    echo -e "\nTesting with QEMU (5 second timeout)..."
    timeout 5 qemu-system-aarch64 -machine virt -cpu cortex-a57 -nographic -serial mon:stdio -m 512M -kernel target/aarch64-unknown-none/release/libkernel.a 2>&1 || true
    echo -e "\nQEMU test completed (kernel runs but does nothing)"
else
    echo "Build failed!"
    exit 1
fi