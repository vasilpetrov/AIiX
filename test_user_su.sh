#!/bin/bash
# Test user functionality and su command

echo "=== Testing User Functionality ==="
echo "Building and starting AIiX..."

cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot
cargo build --release --target x86_64-unknown-uefi
./create_disk_simple.sh

echo "Starting QEMU (10 seconds)..."
echo "Testing:"
echo "1. Check if 'user' account exists"
echo "2. Test 'su' command to switch to root"
echo "3. Test 'whoami' command"

timeout 10 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial mon:stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown 2>&1 | tee test_user_output.txt | grep -i "user\|root\|su\|whoami\|uid\|gid\|home" || echo "No user-related output found"

echo "=== Test Complete ==="
echo "Check test_user_output.txt for full output"