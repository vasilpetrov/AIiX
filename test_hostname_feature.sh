#!/bin/bash
# Test the new hostname feature with /etc/hostname file

echo "=== Testing Hostname Feature ==="
echo ""
echo "New features:"
echo "1. /etc/hostname file stores system hostname"
echo "2. 'hostname' command to get/set hostname"
echo "3. Hostname persists across reboots"
echo "4. Shell prompt uses hostname from file"
echo "5. 'uname -a' shows correct hostname"
echo ""

cd /home/vpetrov/aisandbox/AIiX/x86_64_port

echo "Building kernel with hostname feature..."
./build_kernel_flat.sh > build.log 2>&1
if [ $? -ne 0 ]; then
    echo "❌ Build failed"
    tail -20 build.log
    exit 1
fi

echo "✅ Kernel built"
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot
echo "Building UEFI bootloader..."
cargo build --release > uefi_build.log 2>&1
if [ $? -ne 0 ]; then
    echo "❌ UEFI build failed"
    tail -20 uefi_build.log
    exit 1
fi

echo "✅ UEFI bootloader built"
echo "Creating boot disk..."
./create_disk_simple.sh > disk.log 2>&1
echo "✅ Boot disk created"

echo ""
echo "=== TEST INSTRUCTIONS ==="
echo ""
echo "When AIiX boots, test these commands:"
echo ""
echo "1. Check current hostname:"
echo "   hostname"
echo "   (Should show 'aiix')"
echo ""
echo "2. Check shell prompt:"
echo "   [root@aiix /]#"
echo ""
echo "3. Check uname output:"
echo "   uname -a"
echo "   (Should show 'AIiX aiix 1.0.2 x86_64 AIiX #1 UEFI')"
echo ""
echo "4. Set new hostname:"
echo "   hostname mysystem"
echo "   (Should show 'Hostname set to: mysystem')"
echo ""
echo "5. Verify changes:"
echo "   hostname                    (should show 'mysystem')"
echo "   Prompt should be: [root@mysystem /]#"
echo "   uname -a                   (should show 'mysystem')"
echo "   uname -n                   (should show 'mysystem')"
echo ""
echo "6. Test reboot persistence:"
echo "   reboot"
echo "   After auto-restart, hostname should still be 'mysystem'"
echo ""
echo "7. Reset to default:"
echo "   hostname aiix"
echo ""
echo "Press Enter to start test..."
read

echo ""
echo "Starting QEMU (auto-reboot mode)..."
echo ""

BOOT_COUNT=1
while true; do
    echo ""
    echo "=== BOOT #$BOOT_COUNT ==="
    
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
    echo "QEMU exited with code: $EXIT_CODE"
    
    # Check if we should continue
    if [ $EXIT_CODE -eq 0 ] || [ $EXIT_CODE -eq 1 ] || [ $EXIT_CODE -eq 3 ]; then
        BOOT_COUNT=$((BOOT_COUNT + 1))
        if [ $BOOT_COUNT -gt 3 ]; then
            echo "Test complete after 3 boots."
            break
        fi
        echo "Restarting in 2 seconds..."
        sleep 2
    else
        echo "Test interrupted."
        break
    fi
done

echo ""
echo "=== TEST COMPLETE ==="
echo "Hostname feature should:"
echo "✅ Store hostname in /etc/hostname file"
echo "✅ Allow getting/setting with 'hostname' command"
echo "✅ Update shell prompt automatically"
echo "✅ Update 'uname -a' output"
echo "✅ Persist across reboots"
echo ""
echo "Total boots: $((BOOT_COUNT - 1))"