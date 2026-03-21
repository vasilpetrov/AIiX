#!/bin/bash
# Test network functionality

echo "=== Testing Network ==="
echo "Building kernel..."

cd x86_64_port
./build_kernel_flat.sh 2>&1 | grep -E "(Successfully|Size:)"
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot
cargo build --target x86_64-unknown-uefi --release 2>&1 | tail -2
./create_disk_simple.sh

echo ""
echo "✅ Built! Starting QEMU with network support..."
echo ""

# Run QEMU with network and send commands via expect
timeout 20 qemu-system-x86_64 \
  -bios /usr/share/ovmf/OVMF.fd \
  -drive format=raw,file=uefi_boot.img \
  -netdev user,id=net0 \
  -device e1000,netdev=net0,mac=52:54:00:12:34:56 \
  -serial mon:stdio \
  -nographic \
  -device isa-debug-exit,iobase=0x501,iosize=0x4 \
  -no-reboot 2>&1 | tee /tmp/qemu_output.txt

echo ""
echo "=== Test Complete ==="
grep -A 5 "ifconfig\|ping\|Network Interfaces" /tmp/qemu_output.txt || echo "No network commands found in output"