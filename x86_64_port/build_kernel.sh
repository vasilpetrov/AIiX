#!/bin/bash
set -e

echo "Building AIiX x86_64 kernel..."

# Build the kernel library
cargo +nightly build --target x86_64-unknown-none --release

# Assemble boot code
nasm -f elf64 boot.asm -o boot.o

# Extract kernel object files from static library
ar x target/x86_64-unknown-none/release/libkernel.a

# Link everything together
ld -n -T linker.ld -o kernel.bin boot.o *.o

# Create ISO for QEMU (optional)
mkdir -p iso/boot/grub
cp kernel.bin iso/boot/
cat > iso/boot/grub/grub.cfg << EOF
menuentry "AIiX x86_64 Kernel" {
    multiboot2 /boot/kernel.bin
    boot
}
EOF
grub-mkrescue -o aix-x86_64.iso iso/

echo "Kernel built: kernel.bin"
echo "ISO image: aix-x86_64.iso"
echo ""
echo "To run in QEMU:"
echo "  qemu-system-x86_64 -cdrom aix-x86_64.iso -serial stdio"
echo "Or with VGA:"
echo "  qemu-system-x86_64 -cdrom aix-x86_64.iso -vga std"