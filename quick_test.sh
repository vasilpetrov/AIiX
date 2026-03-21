#!/bin/bash
# Quick test to see if kernel boots

echo "=== Quick AIiX Test ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

echo "Starting QEMU for 3 seconds..."
timeout 3 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown 2>&1 | grep -i "aiix\|welcome\|motd\|shell\|root@" || echo "No expected output found"

echo "=== Done ==="