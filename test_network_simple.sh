#!/bin/bash
# Simple test to check if network initialization works

echo "=== Simple Network Test ==="
echo "Building kernel..."

cd x86_64_port
./build_kernel_flat.sh 2>&1 | grep -E "(Successfully|Size:|error)"
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot
cargo build --target x86_64-unknown-uefi --release 2>&1 | tail -2
./create_disk_simple.sh

echo ""
echo "✅ Built! Starting QEMU with network support..."
echo ""

# Run QEMU interactively
echo "Starting QEMU. You can manually test:"
echo "1. Type 'ifconfig' to see network interfaces"
echo "2. Type 'nettest tx' to test packet transmission"
echo "3. Type 'reboot' to exit"
echo ""
echo "Press Ctrl+A then X to exit QEMU"
echo ""

qemu-system-x86_64 \
  -bios /usr/share/ovmf/OVMF.fd \
  -drive format=raw,file=uefi_boot.img \
  -netdev user,id=net0 \
  -device e1000,netdev=net0,mac=52:54:00:12:34:56 \
  -serial mon:stdio \
  -nographic \
  -device isa-debug-exit,iobase=0x501,iosize=0x4 \
  -no-reboot