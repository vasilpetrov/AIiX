#!/bin/bash
# Test that system boots with "user" as default

echo "=== Testing Default User ==="
echo "Building and starting AIiX..."

cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Kill any existing QEMU processes
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1

# Rebuild if needed
cargo build --release --target x86_64-unknown-uefi 2>/dev/null
./create_disk_simple.sh

echo "Starting QEMU (5 seconds)..."
echo "Expected: Prompt should show [user@aiix ~]# not [root@aiix /]#"
echo ""

timeout 5 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial mon:stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown 2>&1 | tee test_default_user_output.txt | grep -i "user@\|root@\|@aiix\|pwd\|home" || echo "No prompt found"

echo ""
echo "=== Checking output ==="
if grep -q "\[user@aiix" test_default_user_output.txt; then
    echo "✅ SUCCESS: System boots with 'user' as default!"
else
    echo "❌ FAILED: Still showing root or no prompt found"
    echo "Last 10 lines of output:"
    tail -10 test_default_user_output.txt
fi

echo "=== Test Complete ==="