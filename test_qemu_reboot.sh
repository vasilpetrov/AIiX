#!/bin/bash
# Test QEMU reboot functionality

echo "=== Testing QEMU Reboot Functionality ==="
echo ""

cd /home/vpetrov/aisandbox/AIiX/x86_64_port

echo "1. Building kernel with QEMU-compatible reboot..."
./build_kernel_flat.sh > build.log 2>&1
if [ $? -ne 0 ]; then
    echo "   ❌ Build failed"
    cat build.log
    exit 1
fi

echo "   ✅ Kernel built successfully"

echo ""
echo "2. Copying to UEFI bootloader..."
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

echo ""
echo "3. Building UEFI bootloader..."
cd ../uefi_direct_boot
cargo build --release > uefi_build.log 2>&1
if [ $? -ne 0 ]; then
    echo "   ❌ UEFI build failed"
    cat uefi_build.log
    exit 1
fi

echo "   ✅ UEFI bootloader built"

echo ""
echo "4. Creating boot disk..."
./create_disk_simple.sh > disk.log 2>&1
if [ $? -ne 0 ]; then
    echo "   ❌ Disk creation failed"
    cat disk.log
    exit 1
fi

echo "   ✅ Boot disk created"

echo ""
echo "5. Reboot command now supports:"
echo "   - QEMU isa-debug-exit device (clean exit)"
echo "   - ACPI reset (works with -no-reboot flag)"
echo "   - Triple fault (guaranteed reset on real hardware)"
echo ""
echo "6. QEMU command includes:"
echo "   - -device isa-debug-exit,iobase=0x501,iosize=0x4"
echo "   - -no-reboot (exits on ACPI reset attempt)"
echo ""
echo "7. To test:"
echo "   - Run QEMU (command below)"
echo "   - Type 'reboot' in shell"
echo "   - QEMU should exit cleanly"
echo "   - Restart QEMU manually"
echo "   - Shell should work normally (no serial port issues)"
echo ""
echo "=== Starting QEMU ==="
echo ""
echo "Press Ctrl+A then X to exit if reboot doesn't work"
echo ""

qemu-system-x86_64 \
  -bios /usr/share/ovmf/OVMF.fd \
  -drive format=raw,file=uefi_boot.img \
  -net none \
  -serial mon:stdio \
  -nographic \
  -device isa-debug-exit,iobase=0x501,iosize=0x4 \
  -no-reboot

echo ""
echo "=== Test complete ==="
echo "If QEMU exited when you typed 'reboot', the test passed!"
echo "Restart QEMU to verify shell still works."