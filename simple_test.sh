#!/bin/bash
# Simple test to check MOTD

echo "=== Testing AIiX MOTD ==="
echo "Building and running kernel..."

cd /home/vpetrov/aisandbox/AIiX/x86_64_port
cargo build --release --target x86_64-unknown-none
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot
cargo build --release --target x86_64-unknown-uefi
./create_disk_simple.sh

echo "Starting QEMU (will run for 5 seconds)..."
timeout 5 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown 2>&1 | grep -A5 -B5 "motd\|MOTD\|Welcome\|AIiX"

echo "=== Test Complete ==="