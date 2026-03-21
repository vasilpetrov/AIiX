#!/bin/bash
# Interactive test for AIiX

echo "=== Interactive AIiX Test ==="
echo "Starting QEMU with UEFI boot..."
echo "Press Ctrl+A then X to exit QEMU"

cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Run QEMU interactively
qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial mon:stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -monitor none

echo "=== Test Complete ==="