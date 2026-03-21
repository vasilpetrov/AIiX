#!/bin/bash
# QEMU test script for Raspberry Pi 4
# This script runs the AIiX microkernel OS in QEMU for testing

set -e

# Configuration
KERNEL_IMAGE="target/aarch64-unknown-none/release/kernel"
DTB_FILE="boot/bcm2711-rpi-4-b.dtb"
INITRD_FILE="boot/initrd.img"
QEMU_MEMORY="2G"
QEMU_SMP="4"  # 4 cores for Raspberry Pi 4
SERIAL_PORT="5555"

# Check if QEMU is installed
if ! command -v qemu-system-aarch64 &> /dev/null; then
    echo "Error: qemu-system-aarch64 not found"
    echo "Install QEMU with: sudo apt install qemu-system-arm"
    exit 1
fi

# Build the kernel if not exists
if [ ! -f "$KERNEL_IMAGE" ]; then
    echo "Building kernel..."
    make kernel
fi

# Create DTB file if not exists
if [ ! -f "$DTB_FILE" ]; then
    echo "Warning: DTB file not found at $DTB_FILE"
    echo "You may need to download it from Raspberry Pi firmware"
    DTB_FILE=""
fi

# Create initrd if not exists
if [ ! -f "$INITRD_FILE" ]; then
    echo "Creating minimal initrd..."
    mkdir -p boot
    cat > boot/init << 'EOF'
#!/bin/sh
echo "AIiX Microkernel OS - QEMU Test"
echo "Kernel loaded successfully!"
echo "System ready."
exec sh
EOF
    chmod +x boot/init
    (cd boot && find . -print0 | cpio --null -ov --format=newc | gzip -9 > initrd.img 2>/dev/null)
fi

echo "=== Starting QEMU for Raspberry Pi 4 ==="
echo "Kernel: $KERNEL_IMAGE"
echo "Memory: $QEMU_MEMORY"
echo "CPUs: $QEMU_SMP"
echo "Serial console on port: $SERIAL_PORT"
echo ""
echo "Connect to serial console with: telnet localhost $SERIAL_PORT"
echo "Press Ctrl+A then X to exit QEMU"
echo ""

# Run QEMU with Raspberry Pi 4 machine type
qemu-system-aarch64 \
    -M raspi4b \
    -smp "$QEMU_SMP" \
    -m "$QEMU_MEMORY" \
    -kernel "$KERNEL_IMAGE" \
    ${DTB_FILE:+-dtb "$DTB_FILE"} \
    -initrd "$INITRD_FILE" \
    -append "console=ttyAMA0,115200 earlyprintk=serial,ttyAMA0,115200 root=/dev/ram0 rw init=/init" \
    -serial "telnet:localhost:$SERIAL_PORT,server,nowait" \
    -nographic \
    -no-reboot \
    -d guest_errors \
    "$@"

echo ""
echo "=== QEMU session ended ==="