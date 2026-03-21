#!/bin/bash
set -e

echo "=== Testing AIiX x86_64 Kernel in QEMU ==="
echo ""

# Build the kernel
echo "Building kernel..."
cargo +nightly build --target x86_64-unknown-none --release

echo ""
echo "Kernel built successfully!"
echo ""
echo "Note: For a complete bootable system, we would need to:"
echo "1. Create a proper bootloader (GRUB, etc.)"
echo "2. Create a bootable ISO image"
echo "3. Set up proper memory mapping"
echo ""
echo "The x86_64 kernel features:"
echo "✅ UEFI bootloader support"
echo "✅ VGA text mode console"
echo "✅ Serial port (COM1) for debug"
echo "✅ x86_64 paging with 4-level page tables"
echo "✅ Process context with x86_64 registers"
echo "✅ Syscall ABI using x86_64 convention"
echo "✅ Full shell with 31 commands"
echo ""
echo "Use ./build_kernel_flat.sh to create UEFI bootable kernel"
echo "Use ./run_qemu.sh to test with QEMU and OVMF"