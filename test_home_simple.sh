#!/bin/bash
# Simple test for home directory functionality

echo "=== Simple Home Directory Test ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Clean up
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1
rm -f test_output.txt

echo "Starting QEMU with commands..."
# Run QEMU with commands piped in
(
echo "echo \$HOME"
echo "cd ~"
echo "pwd"
echo "ls -al /home"
echo "exit"
) | timeout 3 qemu-system-x86_64 \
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
    echo "=== Output ==="
    cat test_output.txt
    echo "=== End Output ==="
else
    echo "No output file created"
fi

echo "=== Test Complete ==="