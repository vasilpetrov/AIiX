#!/bin/bash
# Create bootable ISO for AIiX kernel

set -e

echo "=== Creating bootable ISO ==="

# Check if kernel exists
if [ ! -f "build/kernel.elf" ]; then
    echo "Error: Kernel ELF not found. Run ./build_proper.sh first."
    exit 1
fi

# Create ISO directory structure
echo "Creating ISO structure..."
mkdir -p iso/boot/grub

# Copy kernel (use ELF, not binary)
cp build/kernel.elf iso/boot/kernel.elf

# Create GRUB config
echo "Creating GRUB config..."
cat > iso/boot/grub/grub.cfg << 'EOF'
menuentry "AIiX x86_64 Kernel" {
    multiboot2 /boot/kernel.elf
    boot
}
EOF

# Check for grub-mkrescue
if ! command -v grub-mkrescue &> /dev/null; then
    echo "Error: grub-mkrescue not found. Install with:"
    echo "  sudo apt-get install grub-pc-bin mtools xorriso"
    exit 1
fi

# Create ISO
echo "Creating ISO image..."
grub-mkrescue -o aix-x86_64.iso iso/

echo ""
echo "=== ISO Created ==="
echo "ISO: aix-x86_64.iso"
echo "Size: $(stat -c%s aix-x86_64.iso 2>/dev/null || echo "unknown") bytes"
echo ""
echo "To test: qemu-system-x86_64 -cdrom aix-x86_64.iso -serial stdio"