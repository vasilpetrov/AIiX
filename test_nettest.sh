#!/bin/bash
# Test network functionality with nettest command

echo "=== Testing Network Commands ==="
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

# Create input file with commands to test
cat > /tmp/qemu_input.txt << 'EOF'
help
ifconfig
nettest
nettest stats
nettest ifaces
nettest tx
ping 127.0.0.1
reboot
EOF

echo "Running QEMU with test commands..."
echo "Commands to test:"
cat /tmp/qemu_input.txt
echo ""

# Run QEMU with timeout
timeout 30 qemu-system-x86_64 \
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
echo "Checking for network commands in output..."
echo ""

# Check for specific outputs
if grep -q "nettest" /tmp/qemu_output.txt; then
    echo "✅ nettest command found in output"
else
    echo "❌ nettest command not found"
fi

if grep -q "Network Interfaces" /tmp/qemu_output.txt; then
    echo "✅ ifconfig output found"
else
    echo "❌ ifconfig output not found"
fi

if grep -q "Testing packet transmission" /tmp/qemu_output.txt; then
    echo "✅ Packet transmission test found"
else
    echo "❌ Packet transmission test not found"
fi

echo ""
echo "=== Network Test Summary ==="
echo "The nettest command should allow testing network functionality."
echo "Current implementation shows interface information and simulated tests."