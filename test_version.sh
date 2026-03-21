#!/bin/bash
# Test script to verify AIiX version

echo "=== Testing AIiX Version ==="
echo ""

# Build fresh
echo "1. Building kernel..."
cd x86_64_port
cargo clean
./build_kernel_flat.sh 2>&1 | tail -2
cd ..

echo ""
echo "2. Checking version in kernel.flat..."
strings x86_64_port/target/x86_64-unknown-none/release/kernel.flat | grep "AIiX v" | head -1

echo ""
echo "3. Checking config.txt version..."
strings x86_64_port/target/x86_64-unknown-none/release/kernel.flat | grep "kernel_version=" | head -1

echo ""
echo "=== Version Verification Complete ==="
echo "Expected: AIiX v1.0.10 'Bugfixes & Stability'"
echo "Expected: kernel_version=1.0.10"