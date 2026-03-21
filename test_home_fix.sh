#!/bin/bash
# Test home directory fix

echo "=== Testing Home Directory Fix ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Create input file with commands
cat > input_test.txt << 'EOF'
echo $HOME
cd ~
pwd
cd /
echo "Testing su command:"
su root
whoami
echo $HOME
exit
whoami
exit
EOF

echo "Starting QEMU with test commands..."
timeout 10 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial mon:stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -nographic < input_test.txt 2>&1 | grep -A 50 "Starting shell" | tail -40

echo "=== Test Complete ==="