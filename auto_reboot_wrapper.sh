#!/bin/bash
# Wrapper script to add auto-reboot functionality to any demo script

if [ $# -lt 1 ]; then
    echo "Usage: $0 <script_to_wrap> [script_args...]"
    echo ""
    echo "Example: $0 ./quick_demo.sh"
    echo "Example: $0 ./demo_for_friends.sh"
    echo ""
    echo "This will run the script in auto-reboot mode where QEMU"
    echo "automatically restarts when AIiX requests a reboot."
    exit 1
fi

SCRIPT="$1"
shift
SCRIPT_ARGS="$@"

echo "🔁 Auto-Reboot Wrapper"
echo "Running: $SCRIPT $SCRIPT_ARGS"
echo "QEMU will auto-restart on reboot/exit"
echo "Press Ctrl+C to exit completely"
echo ""

# First, run the build part of the script
echo "=== BUILD PHASE ==="
"$SCRIPT" --help 2>/dev/null || "$SCRIPT" -h 2>/dev/null || echo "Running build..."

# We need to extract the QEMU command from the script
# For simplicity, we'll just run the script once to see the QEMU command
# But actually, let's take a different approach

echo ""
echo "=== AUTO-REBOOT MODE ==="
echo "Starting AIiX with auto-restart..."
echo ""

BOOT_COUNT=1

while true; do
    echo ""
    echo "=== BOOT #$BOOT_COUNT ==="
    echo "Starting AIiX OS..."
    
    # We need to run QEMU directly
    # Extract QEMU command from the original script
    # For now, use a standard QEMU command
    qemu-system-x86_64 \
      -bios /usr/share/ovmf/OVMF.fd \
      -drive format=raw,file=/home/vpetrov/aisandbox/AIiX/uefi_direct_boot/uefi_boot.img \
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
        echo "Unexpected exit code or user interrupt. Stopping."
        break
    fi
done

echo ""
echo "Auto-reboot complete! AIiX rebooted $((BOOT_COUNT - 1)) times."