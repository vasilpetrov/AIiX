#!/bin/bash
# Test MOTD debug output

echo "=== Testing MOTD Debug ==="
echo "Building bootloader..."
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot
cargo build --release --target x86_64-unknown-uefi
./create_disk_simple.sh

echo "Starting QEMU (5 seconds)..."
echo "Looking for [MOTD] debug output..."
timeout 5 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown 2>&1 | grep -i "motd\|welcome\|aiix\|debug" || echo "No MOTD debug output found"

echo "=== Test Complete ==="