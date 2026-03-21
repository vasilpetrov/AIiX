#!/bin/bash
# Final test for AIiX 1.0.2

echo "=== Final AIiX 1.0.2 Test ==="
echo "Building kernel..."
cd /home/vpetrov/aisandbox/AIiX/x86_64_port
cargo build --release --target x86_64-unknown-none
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

echo "Building bootloader..."
cd ../uefi_direct_boot
cargo build --release --target x86_64-unknown-uefi
./create_disk_simple.sh

echo "Starting QEMU test..."
echo "Will test: ls -al, cat /etc/motd, help, su, id"
echo "Press Ctrl+A then X to exit QEMU"

qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial mon:stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown

echo "=== Test Complete ==="