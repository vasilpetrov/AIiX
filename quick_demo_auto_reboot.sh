#!/bin/bash
# Quick demo with auto-restart on reboot

echo "🚀 AIiX OS Demo with Auto-Reboot"
echo "QEMU will automatically restart when you type 'reboot'"
echo ""

# Build everything
cd /home/vpetrov/aisandbox/AIiX/x86_64_port
echo "Building kernel..."
./build_kernel_flat.sh 2>&1 | grep -E "(Successfully|Size:)"
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot
echo "Building UEFI bootloader..."
cargo build --target x86_64-unknown-uefi --release 2>&1 | tail -2
echo "Creating boot disk..."
./create_disk_simple.sh

echo ""
echo "✅ Built! Starting QEMU with auto-reboot..."
echo "Press Ctrl+C to exit completely"
echo "Press Ctrl+A then X to exit current QEMU instance"
echo ""
echo "When shell starts:"
echo "• Type 'reboot' to see auto-restart in action"
echo "• Type 'he' + Tab to test tab completion"
echo "• Type 'exit' to stop shell (will also restart QEMU)"
echo ""

BOOT_COUNT=1

while true; do
    echo ""
    echo "=== BOOT #$BOOT_COUNT ==="
    echo "Starting AIiX OS..."
    
    # Run QEMU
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
        # These are normal exit codes for reboot/exit
        echo "AIiX requested restart (simulated reboot)..."
        BOOT_COUNT=$((BOOT_COUNT + 1))
        echo "Restarting in 2 seconds..."
        sleep 2
    else
        echo "Unexpected exit code. Stopping."
        break
    fi
done

echo ""
echo "Demo complete! AIiX rebooted $((BOOT_COUNT - 1)) times."