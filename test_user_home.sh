#!/bin/bash
# Test user home directory

echo "=== Testing User Home Directory ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Kill any QEMU processes
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1

# Rebuild
cargo build --release --target x86_64-unknown-uefi 2>/dev/null
./create_disk_simple.sh

echo "Starting QEMU..."
echo "Will run: pwd, echo \$HOME, echo \$USER, id"
echo ""

# Create input file
cat > input.txt << 'EOF'
pwd
echo $HOME
echo $USER
id
exit
EOF

timeout 5 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial mon:stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown < input.txt 2>&1 | tee test_home_output.txt | grep -v "^$" | tail -20

echo ""
echo "=== Test Complete ==="