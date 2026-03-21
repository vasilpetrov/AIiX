#!/bin/bash
# Test script to demonstrate the version verification improvements

echo "=== Testing AIiX Version Verification Improvements ==="
echo ""
echo "1. Testing --verify-only flag (should show version 1.0.9):"
echo "--------------------------------------------------------"
./quick_demo.sh --verify-only 2>&1 | grep -A2 "Verifying kernel version"
echo ""

echo "2. Testing --clean flag (forces rebuild):"
echo "-----------------------------------------"
./quick_demo.sh --clean --verify-only 2>&1 | grep -A2 "Cleaning previous builds"
echo ""

echo "3. Testing --help flag:"
echo "-----------------------"
./quick_demo.sh --help 2>&1 | head -20
echo ""

echo "4. Testing dependency check (simulated):"
echo "----------------------------------------"
echo "Run: ./quick_demo.sh --verify-only"
echo "It will check for: cargo, nasm, ld, objcopy, mkfs.fat, mmd, mcopy, qemu-system-x86_64, OVMF firmware"
echo ""

echo "5. Testing version mismatch detection:"
echo "--------------------------------------"
echo "To test this manually:"
echo "1. Edit x86_64_port/Cargo.toml to change version to 1.0.7"
echo "2. Run: ./quick_demo.sh --verify-only"
echo "3. It should show: '❌ Version mismatch! Expected 1.0.9, got 1.0.7'"
echo "4. Fix version back to 1.0.8"
echo ""

echo "✅ Improved quick_demo.sh features:"
echo "   - Version verification before running"
echo "   - Clean build option to force rebuild"
echo "   - Dependency checking"
echo "   - Error handling for failed builds"
echo "   - Timeout protection for hanging QEMU"
echo "   - Colored output for better readability"
echo "   - Auto-reboot mode with safety limit (5 boots max)"
echo ""