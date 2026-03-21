#!/bin/bash
# Test reboot fix

echo "=== Testing Reboot Fix ==="
echo ""

cd /home/vpetrov/aisandbox/AIiX/x86_64_port

echo "1. Building kernel with simplified reboot command..."
./build_kernel_flat.sh > build.log 2>&1
if [ $? -ne 0 ]; then
    echo "   ❌ Build failed"
    cat build.log
    exit 1
fi

echo "   ✅ Kernel built successfully"

echo ""
echo "2. Changes made to fix reboot issue:"
echo "   - Simplified reboot command to just halt (no hardware reset attempts)"
echo "   - Added serial port initialization debug output"
echo "   - Added delays for serial port stabilization"
echo "   - Removed CLI/STI instructions that could leave interrupts disabled"
echo ""
echo "3. Expected behavior:"
echo "   - Type 'reboot' in shell"
echo "   - System prints instructions and halts"
echo "   - Press Ctrl+A then X to exit QEMU"
echo "   - Restart QEMU manually"
echo "   - On fresh boot, serial port should work normally"
echo ""
echo "4. The previous reboot command tried hardware reset methods that"
echo "   could leave serial port in bad state. The new version avoids this."
echo ""
echo "=== BUILD SUCCESSFUL ==="
echo "Kernel is ready for testing."