#!/bin/bash
# Quick one-liner demo for showing friends - AUTO-REBOOT BY DEFAULT!

echo "🚀 AIiX OS Demo - Boots in 5 seconds!"
echo ""

# Parse command line arguments
SINGLE_BOOT=false
FORCE_CLEAN=false

for arg in "$@"; do
    case $arg in
        --single-boot|-s)
            SINGLE_BOOT=true
            ;;
        --clean|-c)
            FORCE_CLEAN=true
            ;;
        --help|-h)
            echo "Usage: $0 [OPTIONS]"
            echo "Options:"
            echo "  -s, --single-boot    Single boot mode (legacy behavior)"
            echo "  -c, --clean          Force clean rebuild"
            echo "  -h, --help           Show this help"
            echo ""
            echo "Default: Auto-reboot mode (QEMU restarts automatically)"
            exit 0
            ;;
    esac
done

if [ "$SINGLE_BOOT" = true ]; then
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

if [ "$FORCE_CLEAN" = true ]; then
    echo "⚠️  Force clean rebuild enabled"
    echo ""
fi

echo "Building everything fresh..."

# Clean build to ensure latest version
if [ "$FORCE_CLEAN" = true ]; then
    echo "Performing forced clean rebuild..."
    cd x86_64_port
    cargo clean
    cd ../uefi_direct_boot
    cargo clean
    cd ..
    echo "Clean complete."
    echo ""
fi

# Build kernel
echo "Building kernel..."
cd x86_64_port
./build_kernel_flat.sh 2>&1 | grep -E "(Successfully|Size:|error:|warning:)" || true
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

cd ../uefi_direct_boot

echo "Building UEFI bootloader..."
cargo build --target x86_64-unknown-uefi --release 2>&1 | tail -5

# Fix lock issue: remove old image file if it exists
echo "Creating fresh disk image..."
rm -f uefi_boot.img 2>/dev/null || true
./create_disk_simple.sh

# Verify version was built correctly
echo ""
echo "✅ Built! Verifying version..."
if strings ../x86_64_port/target/x86_64-unknown-none/release/kernel.flat 2>/dev/null | grep -q "AIiX v1.0.9"; then
    echo "✅ Version check: AIiX v1.0.9 found in kernel"
else
    echo "⚠️  Version check: Could not find AIiX v1.0.9 in kernel"
    echo "   This may indicate a build cache issue. Try --clean option."
fi

echo "Starting QEMU with UEFI..."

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
    
    # Fix lock issue: ensure image file is not locked before starting QEMU
    if [ -f uefi_boot.img ]; then
        echo "Checking disk image lock..."
        # Try to remove any locks by touching the file
        touch uefi_boot.img 2>/dev/null || echo "Note: Could not touch image file (may be locked)"
    fi
    
    # Run QEMU once with network support
    qemu-system-x86_64 \
      -bios /usr/share/ovmf/OVMF.fd \
      -drive format=raw,file=uefi_boot.img \
      -netdev user,id=net0 \
      -device e1000,netdev=net0,mac=52:54:00:12:34:56 \
      -serial mon:stdio \
      -nographic \
      -device isa-debug-exit,iobase=0x501,iosize=0x4 \
      -no-reboot 2>&1
    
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
    echo "For clean rebuild: ./quick_demo.sh --clean"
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
        
        # Fix lock issue: ensure image file is not locked
        if [ -f uefi_boot.img ]; then
            echo "Checking for image lock..."
            # Try to remove lock by touching the file
            touch uefi_boot.img 2>/dev/null || true
        fi
        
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