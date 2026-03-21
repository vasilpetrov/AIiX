#!/bin/bash
# Test home directory functionality

echo "=== Testing Home Directory Functionality ==="
cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Clean up
pkill -f qemu-system-x86_64 2>/dev/null
sleep 1
rm -f uefi_boot.img test_home_output.txt

# Rebuild
echo "Rebuilding..."
./create_disk.sh

echo "Starting QEMU test..."
echo "Will test:"
echo "1. echo \$HOME command"
echo "2. cd ~ command"
echo "3. pwd command"
echo "4. ls -al /home command"

# Run QEMU with interactive serial
qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -nographic << 'EOF'
echo $HOME
cd ~
pwd
ls -al /home
exit
EOF

echo "=== Test Complete ==="