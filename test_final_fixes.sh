#!/bin/bash
# Test final fixes for MOTD and user creation

echo "=== Testing AIiX 1.0.2 Final Fixes ==="
echo "Building bootloader..."
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot
cargo build --release --target x86_64-unknown-uefi
./create_disk_simple.sh

echo "Starting QEMU test..."
echo "Will test:"
echo "1. MOTD display (should show ASCII art)"
echo "2. ls -al command"
echo "3. su command to switch to 'user'"
echo "4. id command to verify user"
echo "5. exit back to root"
echo ""
echo "Press Ctrl+A then X to exit QEMU"

qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial mon:stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown

echo "=== Test Complete ==="