#!/bin/bash
# Simple boot test with timeout

echo "=== Simple Boot Test ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Clean up
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1
rm -f uefi_boot.img test_output.txt

# Rebuild
echo "Rebuilding..."
cargo build --release --target x86_64-unknown-uefi 2>/dev/null
./create_disk_simple.sh

echo "Starting QEMU (2 seconds)..."
# Run QEMU with output to file
timeout 2 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial file:test_output.txt \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -nographic 2>/dev/null

echo "Checking output..."
if [ -f test_output.txt ]; then
    echo "Output file size: $(wc -l < test_output.txt) lines"
    echo "Last 20 lines:"
    tail -20 test_output.txt
else
    echo "No output file created"
fi

echo "=== Test Complete ==="