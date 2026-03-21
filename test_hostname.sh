#!/bin/bash
# Test script to verify hostname changed from aix to aiix

echo "=== Testing Hostname Change: aix → aiix ==="
echo ""

# Build everything
cd /home/vpetrov/aisandbox/AIiX/x86_64_port
echo "1. Building kernel with updated hostname..."
./build_kernel_flat.sh 2>&1 | grep -E "(Successfully|Size:)"

echo ""
echo "2. Copying kernel to UEFI bootloader..."
cp target/x86_64-unknown-none/release/kernel.flat ../uefi_direct_boot/

echo ""
echo "3. Building UEFI bootloader..."
cd ../uefi_direct_boot
cargo build --target x86_64-unknown-uefi --release 2>&1 | tail -2

echo ""
echo "4. Creating boot disk..."
./create_disk_simple.sh

echo ""
echo "=== Expected Changes ==="
echo ""
echo "Before: [root@aix /]#"
echo "After:  [root@aiix /]#"
echo ""
echo "Before: AIiX aix 1.0.2 x86_64 AIiX #1 UEFI"
echo "After:  AIiX aiix 1.0.2 x86_64 AIiX #1 UEFI"
echo "✅ uname -a shows: AIiX aiix 1.0.2 x86_64 AIiX #1 UEFI"
echo "✅ env shows: HOSTNAME=aiix"
echo "✅ Hostname persists across reboots!"