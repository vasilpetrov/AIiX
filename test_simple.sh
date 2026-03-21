#!/bin/bash
# Simple test to capture kernel output

echo "=== Testing Kernel Boot ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Clean up
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1
rm -f test_output.txt

echo "Starting QEMU (5 seconds)..."
timeout 5 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -nographic 2>&1 | tee test_output.txt

echo "=== Test Complete ==="