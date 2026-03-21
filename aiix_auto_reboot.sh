#!/bin/bash
# AIiX OS with automatic reboot simulation
# When you type 'reboot', QEMU restarts automatically

echo "╔══════════════════════════════════════════════════════════════╗"
echo "║              AIiX OS - AUTO-REBOOT SIMULATION               ║"
echo "║        Simulates real hardware reboot in QEMU               ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo ""
echo "🎯 Features demonstrated:"
echo "• Tab completion (press Tab!)"
echo "• 19 shell commands"
echo "• Auto-reboot when you type 'reboot'"
echo "• Persistent across reboots"
echo ""

# Build everything first
echo "=== BUILDING AIiX OS ==="
cd /home/vpetrov/aisandbox/AIiX/x86_64_port
echo "Building kernel..."
if ! ./build_kernel_flat.sh > build.log 2>&1; then
    echo "❌ Kernel build failed!"
    tail -20 build.log
    exit 1
fi
KERNEL_SIZE=$(stat -c%s target/x86_64-unknown-none/release/kernel.flat 2>/dev/null || echo "0")
echo "✅ Kernel built: $KERNEL_SIZE bytes"

echo ""
echo "Copying to UEFI bootloader..."
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot
echo "Building UEFI bootloader..."
if ! cargo build --release > uefi_build.log 2>&1; then
    echo "❌ UEFI build failed!"
    tail -20 uefi_build.log
    exit 1
fi
echo "✅ UEFI bootloader built"

echo ""
echo "Creating boot disk..."
if ! ./create_disk_simple.sh > disk.log 2>&1; then
    echo "❌ Disk creation failed!"
    cat disk.log
    exit 1
fi
echo "✅ Boot disk created"

echo ""
echo "=== AUTO-REBOOT SIMULATION ==="
echo "When you type 'reboot' in AIiX shell:"
echo "1. QEMU will exit (simulated power off)"
echo "2. Script waits 2 seconds (simulated BIOS POST)"
echo "3. QEMU restarts (simulated boot)"
echo ""
echo "Controls:"
echo "• Press Ctrl+C to exit completely"
echo "• Press Ctrl+A then X to exit current QEMU instance"
echo "• Type 'reboot' in shell to test auto-reboot"
echo "• Type 'exit' in shell to stop shell (also triggers reboot)"
echo ""

BOOT_COUNT=1
TOTAL_REBOOTS=0

while true; do
    echo ""
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo "🖥️   BOOT #$BOOT_COUNT"
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo "Booting AIiX OS..."
    echo ""
    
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
        if [ $BOOT_COUNT -eq 1 ]; then
            echo "💡 First boot complete! AIiX is running."
            echo "   Try: 'help', 'ls', or 'reboot' to test auto-reboot"
        else
            echo "🔄 Reboot requested! Simulating system restart..."
            TOTAL_REBOOTS=$((TOTAL_REBOOTS + 1))
        fi
        
        BOOT_COUNT=$((BOOT_COUNT + 1))
        
        if [ $BOOT_COUNT -gt 10 ]; then
            echo ""
            echo "⚠️  Maximum reboot limit reached (10 boots)"
            echo "   Stopping to prevent infinite loop."
            break
        fi
        
        echo "⏳ Waiting 2 seconds (simulating BIOS POST)..."
        sleep 2
        echo "🚀 Restarting AIiX..."
    else
        echo ""
        echo "🛑 Unexpected exit or user interrupt."
        break
    fi
done

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "🏁 AUTO-REBOOT SIMULATION COMPLETE"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "📊 Statistics:"
echo "• Total boots: $((BOOT_COUNT - 1))"
echo "• User-triggered reboots: $TOTAL_REBOOTS"
echo ""
echo "To run again: ./aiix_auto_reboot.sh"
echo "For single boot: ./quick_demo.sh"