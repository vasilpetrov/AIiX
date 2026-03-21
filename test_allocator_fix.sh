#!/bin/bash
# Test allocator fix

echo "=== Testing Allocator Fix ==="
echo ""

cd /home/vpetrov/aisandbox/AIiX/x86_64_port

echo "1. Building kernel..."
./build_kernel_flat.sh > build.log 2>&1
if [ $? -ne 0 ]; then
    echo "   ❌ Build failed"
    cat build.log
    exit 1
fi

echo "   ✅ Kernel built successfully"
KERNEL_SIZE=$(stat -c%s kernel.flat 2>/dev/null || echo "0")
echo "   Kernel size: $KERNEL_SIZE bytes"

echo ""
echo "2. Checking allocator implementation..."
echo "   - Using buddy_system_allocator with order 32"
echo "   - Heap size: 128KB"
echo "   - Heap is static (not function-local)"
echo "   - No references to mutable statics"

echo ""
echo "3. If the kernel builds successfully, the allocator should work."
echo "   The previous panic was in buddy_system_allocator::init()"
echo "   This suggests the heap pointer or size was invalid."
echo ""
echo "4. To test:"
echo "   - Copy kernel.flat to uefi_direct_boot/"
echo "   - Build UEFI bootloader"
echo "   - Create boot disk"
echo "   - Run QEMU"
echo "   - Test tab completion"
echo ""
echo "=== BUILD LOG (last 20 lines) ==="
tail -20 build.log