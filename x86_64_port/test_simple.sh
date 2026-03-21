#!/bin/bash
# Simple test to verify the kernel ELF is valid

echo "=== Kernel Analysis ==="
echo "File: build/kernel.elf"
echo "Size: $(stat -c%s build/kernel.elf 2>/dev/null || echo "unknown") bytes"

if [ ! -f "build/kernel.elf" ]; then
    echo "Error: Kernel not found"
    exit 1
fi

echo ""
echo "=== ELF Information ==="
readelf -h build/kernel.elf | grep -E "(Class|Machine|Type|Entry)"
echo ""
echo "=== Sections ==="
readelf -S build/kernel.elf | head -10
echo ""
echo "=== Multiboot Header ==="
objdump -s -j .multiboot_header build/kernel.elf
echo ""
echo "=== First 64 bytes of .text ==="
objdump -s -j .text build/kernel.elf | head -5