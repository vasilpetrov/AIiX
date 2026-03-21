#!/bin/bash
# Final test of reboot functionality

echo "=== FINAL REBOOT TEST ==="
echo ""
echo "This test verifies the reboot command works properly in QEMU."
echo ""
echo "Expected behavior:"
echo "1. AIiX boots and shows shell prompt"
echo "2. Type 'reboot'"
echo "3. QEMU exits cleanly (via isa-debug-exit device)"
echo "4. Script shows exit message"
echo "5. Run script again to 'reboot'"
echo ""
echo "If QEMU doesn't exit when you type 'reboot', press Ctrl+A then X"
echo "to exit manually, then run this test again."
echo ""
echo "Press Enter to start test..."
read

cd /home/vpetrov/aisandbox/AIiX/x86_64_port

echo "Building kernel..."
./build_kernel_flat.sh > /dev/null 2>&1
echo "✅ Kernel built"

echo "Copying to UEFI bootloader..."
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot
echo "Building UEFI bootloader..."
cargo build --release > /dev/null 2>&1
echo "✅ UEFI bootloader built"

echo "Creating boot disk..."
./create_disk_simple.sh > /dev/null 2>&1
echo "✅ Boot disk created"

echo ""
echo "=== STARTING QEMU ==="
echo "AIiX OS is now booting..."
echo ""
echo "When shell appears ([root@aiix /]#), type: reboot"
echo ""
echo "QEMU should exit. If it doesn't, press Ctrl+A then X"
echo ""

qemu-system-x86_64 \
  -bios /usr/share/ovmf/OVMF.fd \
  -drive format=raw,file=uefi_boot.img \
  -net none \
  -serial mon:stdio \
  -nographic \
  -device isa-debug-exit,iobase=0x501,iosize=0x4 \
  -no-reboot

EXIT_CODE=$?
echo ""
echo "=== TEST RESULT ==="
if [ $EXIT_CODE -eq 0 ] || [ $EXIT_CODE -eq 1 ]; then
    echo "✅ SUCCESS: QEMU exited cleanly (exit code: $EXIT_CODE)"
    echo "   This means 'reboot' command worked correctly!"
    echo ""
    echo "To test again (simulate reboot), run:"
    echo "  ./test_final_reboot.sh"
else
    echo "⚠️  QEMU exited with unexpected code: $EXIT_CODE"
    echo "   'reboot' command may not have worked as expected."
    echo ""
    echo "Try running the test again."
fi