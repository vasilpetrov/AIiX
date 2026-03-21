#!/bin/bash
# Test script for AIiX boot with command input

set -e

echo "=== Testing AIiX 1.0.2 Boot ==="
echo "Building fresh kernel..."
cd /home/vpetrov/aisandbox/AIiX/x86_64_port
cargo build --release --target x86_64-unknown-none

echo "Copying kernel to bootloader..."
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

echo "Building UEFI bootloader..."
cd ../uefi_direct_boot
cargo build --release --target x86_64-unknown-uefi

echo "Creating bootable image..."
./create_disk_simple.sh

echo "Starting QEMU test with command input..."
echo "Commands to test:"
echo "1. help"
echo "2. ls -al"
echo "3. cat /etc/motd"
echo "4. su"
echo "5. id"
echo "6. exit"

# Create a named pipe for input
rm -f qemu_input
mkfifo qemu_input

# Start QEMU in background with input from pipe
(
    # Send commands after a delay
    sleep 3
    echo "help"
    sleep 1
    echo "ls -al"
    sleep 1
    echo "cat /etc/motd"
    sleep 1
    echo "su"
    sleep 1
    echo "exit"
    sleep 1
) > qemu_input &

# Run QEMU with input from pipe
timeout 10 qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -serial stdio \
    -m 512M \
    -no-reboot \
    -no-shutdown \
    -monitor none \
    < qemu_input 2>&1 | tee test_output.log

# Clean up
rm -f qemu_input

echo "=== Test Complete ==="
echo "Output saved to test_output.log"