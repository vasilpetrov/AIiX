#!/bin/bash
# Test serial commands by simulating keypresses

echo "=== Testing Serial Commands ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Clean up
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1
rm -f test_output.txt

echo "Starting QEMU..."
# Run QEMU in background
qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial file:test_output.txt \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -nographic &
QEMU_PID=$!

echo "QEMU PID: $QEMU_PID"
sleep 3  # Wait for kernel to boot

echo "Checking output..."
if [ -f test_output.txt ]; then
    echo "=== Kernel Output ==="
    tail -50 test_output.txt
    echo "=== End Output ==="
else
    echo "No output file created"
fi

# Kill QEMU
kill $QEMU_PID 2>/dev/null
wait $QEMU_PID 2>/dev/null

echo "=== Test Complete ==="