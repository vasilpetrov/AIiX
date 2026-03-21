#!/bin/bash
# Test boot with user as default

echo "=== Testing Boot with User as Default ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Clean up
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1
rm -f test_boot_user.txt

echo "Starting QEMU (3 seconds)..."
timeout 3 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial file:test_boot_user.txt \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -nographic 2>/dev/null

echo "Checking output..."
if [ -f test_boot_user.txt ]; then
    echo "Output file created with $(wc -l < test_boot_user.txt) lines"
    echo "=== Last 50 lines (filtered) ==="
    # Filter out escape sequences and show last 50 lines
    cat test_boot_user.txt | sed 's/\x1b\[[0-9;]*[a-zA-Z]//g' | tail -50
    echo "=== End Output ==="
    
    # Check for kernel panic or errors
    if grep -i "panic\|error\|fail" test_boot_user.txt; then
        echo "*** WARNING: Found errors in output ***"
    fi
else
    echo "No output file created - kernel may not have booted"
fi

echo "=== Test Complete ==="