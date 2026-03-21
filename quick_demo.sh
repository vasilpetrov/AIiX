#!/bin/bash
# Quick one-liner demo for showing friends - AUTO-REBOOT BY DEFAULT!

echo "🚀 AIiX OS Demo - Boots in 5 seconds!"
echo ""

# Check for single-boot argument (opposite of before)
SINGLE_BOOT=false
if [ "$1" = "--single-boot" ] || [ "$1" = "-s" ]; then
    SINGLE_BOOT=true
    echo "Single boot mode enabled (legacy behavior)"
    echo "QEMU will exit when you type 'reboot'"
    echo "Run script again to restart"
    echo ""
else
    echo "🔥 AUTO-REBOOT MODE (DEFAULT)"
    echo "QEMU will restart automatically when you type 'reboot'"
    echo "Press Ctrl+C to exit completely"
    echo ""
fi

echo "Building everything fresh..."

# Build everything
cd x86_64_port
./build_kernel_flat.sh 2>&1 | grep -E "(Successfully|Size:)"
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot
cargo build --target x86_64-unknown-uefi --release 2>&1 | tail -2
./create_disk_simple.sh

echo ""
echo "✅ Built! Starting QEMU with UEFI..."

if [ "$SINGLE_BOOT" = true ]; then
    echo "Press Ctrl+A then X to exit"
    echo ""
    echo "Try these commands when shell starts:"
    echo "• help          - Show all 20 commands"
    echo "• ls            - List files"
    echo "• uname -a      - Show system info"
    echo "• hostname      - Show/set system hostname"
    echo "• Type 'he' + Tab - Auto-complete to 'help'"
    echo "• Type 'e' + Tab Tab - See: echo, env, exit"
    echo "• reboot        - Exit QEMU (simulated reboot)"
    echo ""
    echo "Starting QEMU (AIiX OS)..."
    echo ""
    
    # Run QEMU once with network support
    qemu-system-x86_64 \
      -bios /usr/share/ovmf/OVMF.fd \
      -drive format=raw,file=uefi_boot.img \
      -netdev user,id=net0 \
      -device e1000,netdev=net0,mac=52:54:00:12:34:56 \
      -serial mon:stdio \
      -nographic \
      -device isa-debug-exit,iobase=0x501,iosize=0x4 \
      -no-reboot
    
    EXIT_CODE=$?
    echo ""
    # isa-debug-exit exits with (value << 1) | 1
    if [ $EXIT_CODE -eq 0 ] || [ $EXIT_CODE -eq 1 ] || [ $EXIT_CODE -eq 3 ]; then
        echo "✅ QEMU exited cleanly (exit code: $EXIT_CODE)"
        if [ $EXIT_CODE -eq 1 ] || [ $EXIT_CODE -eq 3 ]; then
            echo "   This is the expected exit code for 'reboot' command!"
        fi
        echo "   Run this script again to 'reboot' the system."
    else
        echo "⚠️  QEMU exited with code: $EXIT_CODE"
        echo "   This might indicate an error."
    fi
    echo ""
    echo "To run AIiX again, execute: ./quick_demo.sh"
    echo "For single boot mode (legacy): ./quick_demo.sh --single-boot"
else
    # Auto-reboot mode
    echo "Press Ctrl+C to exit completely"
    echo "Press Ctrl+A then X to exit current QEMU instance"
    echo ""
    echo "When shell starts:"
    echo "• Type 'reboot' to see auto-restart in action"
    echo "• Type 'exit' to stop shell (will also restart)"
    echo ""
    
    BOOT_COUNT=1
    
    while true; do
        echo ""
        echo "=== BOOT #$BOOT_COUNT ==="
        echo "Starting AIiX OS..."
        
        # Run QEMU with network support
        qemu-system-x86_64 \
          -bios /usr/share/ovmf/OVMF.fd \
          -drive format=raw,file=uefi_boot.img \
          -netdev user,id=net0 \
          -device e1000,netdev=net0,mac=52:54:00:12:34:56 \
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
fi