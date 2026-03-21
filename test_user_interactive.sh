#!/bin/bash
# Interactive test for user functionality

echo "=== Interactive User Test ==="
echo "Testing 'user' account and 'su' command"
echo ""

cd /home/vpetrov/aisandbox/AIiX/uefi_direct_boot

# Copy latest kernel
cp ../x86_64_port/target/x86_64-unknown-none/release/kernel.flat .

# Rebuild bootloader if needed
cargo build --release --target x86_64-unknown-uefi 2>/dev/null
./create_disk_simple.sh

echo "Starting QEMU with input script..."
echo "Test commands to be sent:"
echo "1. whoami"
echo "2. id"
echo "3. su user"
echo "4. whoami"
echo "5. id"
echo "6. su root"
echo "7. whoami"
echo "8. exit"
echo ""

# Create input script
cat > input_commands.txt << 'EOF'
whoami
id
su user
whoami
id
su root
whoami
exit
EOF

# Run QEMU with input
timeout 10 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial mon:stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown < input_commands.txt 2>&1 | tee test_interactive_output.txt | grep -A1 -B1 "root@\|user@\|whoami\|id\|su\|Switched\|UID\|GID"

echo ""
echo "=== Test Complete ==="
echo "Full output in test_interactive_output.txt"