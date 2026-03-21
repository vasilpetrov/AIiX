#!/bin/bash
# Test auto-switch to user after boot

echo "=== Testing Auto-Switch to User ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Clean up
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1
rm -f test_auto_switch.txt

echo "Starting QEMU (4 seconds)..."
timeout 4 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial file:test_auto_switch.txt \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -nographic 2>/dev/null

echo "Checking output..."
if [ -f test_auto_switch.txt ]; then
    echo "Output file size: $(wc -l < test_auto_switch.txt) lines"
    echo "=== Output (last 100 lines, filtered) ==="
    # Filter out escape sequences and show last 100 lines
    cat test_auto_switch.txt | sed 's/\x1b\[[0-9;]*[a-zA-Z]//g' | tail -100
    echo "=== End Output ==="
    
    # Check for key messages
    echo "=== Checking for key messages ==="
    if grep -i "switched to user" test_auto_switch.txt; then
        echo "✓ Found 'Switched to user' message"
    else
        echo "✗ Did not find 'Switched to user' message"
    fi
    
    if grep -i "uid=1000" test_auto_switch.txt || grep -i "uid=.*user" test_auto_switch.txt; then
        echo "✓ Found UID 1000 or user in output"
    else
        echo "✗ Did not find UID 1000 or user in output"
    fi
else
    echo "No output file created"
fi

echo "=== Test Complete ==="