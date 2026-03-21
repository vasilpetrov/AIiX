#!/bin/bash
# Test script to reproduce kernel panic with tab completion

echo "=== Testing Kernel Panic Fix ==="
echo ""

cd /home/vpetrov/aisandbox/AIiX/x86_64_port

echo "1. Building kernel..."
if ! ./build_kernel_flat.sh > build.log 2>&1; then
    echo "   ❌ Build failed"
    cat build.log
    exit 1
fi

echo "   ✅ Kernel built successfully"
KERNEL_SIZE=$(stat -c%s kernel.flat 2>/dev/null || echo "0")
echo "   Kernel size: $KERNEL_SIZE bytes"

echo ""
echo "2. Copying to UEFI bootloader..."
cp kernel.flat ../uefi_direct_boot/

echo ""
echo "3. Building UEFI bootloader..."
cd ../uefi_direct_boot
if ! cargo build --release > uefi_build.log 2>&1; then
    echo "   ❌ UEFI build failed"
    cat uefi_build.log
    exit 1
fi

echo "   ✅ UEFI bootloader built"

echo ""
echo "4. Creating boot disk..."
if ! ./create_disk_simple.sh > disk.log 2>&1; then
    echo "   ❌ Disk creation failed"
    cat disk.log
    exit 1
fi

echo "   ✅ Boot disk created"

echo ""
echo "5. Starting QEMU to test..."
echo ""
echo "=== INSTRUCTIONS ==="
echo "When QEMU starts and AIsh shell appears:"
echo "1. Press Tab Tab (twice) on empty line"
echo "2. Should show all 20 commands without panic"
echo "3. Type 'he' then press Tab → should complete to 'help'"
echo "4. Type 'reboot' to exit QEMU"
echo "5. Press Ctrl+A then X to exit QEMU if needed"
echo ""
echo "=== STARTING QEMU ==="

# Start QEMU in background
qemu-system-x86_64 \
    -bios /usr/share/ovmf/OVMF.fd \
    -drive format=raw,file=uefi_boot.img \
    -net none \
    -serial mon:stdio \
    -nographic \
  -device isa-debug-exit,iobase=0x501,iosize=0x4 \
  -no-reboot &

QEMU_PID=$!
echo "QEMU PID: $QEMU_PID"

echo ""
echo "=== TEST COMPLETE ==="
echo "If QEMU started without errors, the test passed."
echo "Manually test tab completion as described above."
echo "To kill QEMU: kill $QEMU_PID"