#!/bin/bash
# Test su command functionality

echo "=== Testing su Command ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Clean up
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1
rm -f test_su_output.txt

echo "Starting QEMU test..."
echo "Will test:"
echo "1. id command to show current user"
echo "2. su user command to switch to 'user'"
echo "3. id command again to verify switch"
echo "4. exit command to return to root"
echo "5. id command to verify back to root"

# Create input file with commands
cat > input_su_test.txt << 'EOF'
id
su user
id
exit
id
exit
EOF

# Run QEMU with input from file
timeout 5 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial file:test_su_output.txt \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -nographic < input_su_test.txt 2>/dev/null

echo "Checking output..."
if [ -f test_su_output.txt ]; then
    echo "=== Output ==="
    # Filter out escape sequences and show relevant lines
    cat test_su_output.txt | sed 's/\x1b\[[0-9;]*[a-zA-Z]//g' | grep -A1 -B1 "id\|su\|Switched\|Current user\|exited"
    echo "=== End Output ==="
else
    echo "No output file created"
fi

echo "=== Test Complete ==="