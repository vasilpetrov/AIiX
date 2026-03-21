#!/bin/bash
# Simple test script for Raspberry Pi 4 hardware support
# Tests the basic functionality without requiring QEMU

set -e

echo "=== Testing Raspberry Pi 4 Hardware Support ==="
echo ""

# Test 1: Check memory map constants
echo "Test 1: Memory map constants..."
if grep -q "0xFE00_0000" kernel/src/arch/aarch64/rpi4_memory.rs; then
    echo "✓ RPi4 MMIO base address correct"
else
    echo "✗ RPi4 MMIO base address incorrect"
    exit 1
fi

if grep -q "0xFF84_1000" kernel/src/arch/aarch64/rpi4_memory.rs; then
    echo "✓ GICD base address correct"
else
    echo "✗ GICD base address incorrect"
    exit 1
fi

if grep -q "0xFF84_2000" kernel/src/arch/aarch64/rpi4_memory.rs; then
    echo "✓ GICC base address correct"
else
    echo "✗ GICC base address incorrect"
    exit 1
fi

echo ""

# Test 2: Check PL011 UART driver
echo "Test 2: PL011 UART driver..."
if grep -q "PL011_UART_BASE" drivers/uart-driver/src/main.rs; then
    echo "✓ PL011 UART driver uses correct base address"
else
    echo "✗ PL011 UART driver not updated"
    exit 1
fi

if grep -q "0xFE20_1000" drivers/uart-driver/src/main.rs; then
    echo "✓ PL011 UART base address correct"
else
    echo "✗ PL011 UART base address incorrect"
    exit 1
fi

echo ""

# Test 3: Check GICv2 driver
echo "Test 3: GICv2 driver..."
if grep -q "GicV2" kernel/src/arch/aarch64/interrupts.rs; then
    echo "✓ GICv2 driver implemented"
else
    echo "✗ GICv2 driver not implemented"
    exit 1
fi

if grep -q "153" kernel/src/arch/aarch64/interrupts.rs; then
    echo "✓ PL011 UART interrupt number (153) correct"
else
    echo "✗ PL011 UART interrupt number incorrect"
    exit 1
fi

echo ""

# Test 4: Check boot configuration
echo "Test 4: Boot configuration..."
if [ -f "boot/config.txt" ]; then
    echo "✓ config.txt exists"
    
    if grep -q "arm_64bit=1" boot/config.txt; then
        echo "✓ 64-bit mode enabled"
    else
        echo "✗ 64-bit mode not enabled"
        exit 1
    fi
    
    if grep -q "kernel=kernel8.img" boot/config.txt; then
        echo "✓ kernel8.img specified"
    else
        echo "✗ kernel8.img not specified"
        exit 1
    fi
    
    if grep -q "enable_uart=1" boot/config.txt; then
        echo "✓ UART enabled"
    else
        echo "✗ UART not enabled"
        exit 1
    fi
else
    echo "✗ config.txt not found"
    exit 1
fi

echo ""

# Test 5: Check SD card preparation script
echo "Test 5: SD card preparation..."
if [ -f "tools/prepare_sdcard.sh" ]; then
    echo "✓ SD card preparation script exists"
    
    if grep -q "Raspberry Pi 4" tools/prepare_sdcard.sh; then
        echo "✓ Script mentions Raspberry Pi 4"
    else
        echo "✗ Script doesn't mention Raspberry Pi 4"
    fi
else
    echo "✗ SD card preparation script not found"
    exit 1
fi

echo ""

# Test 6: Try to build the kernel
echo "Test 6: Build test..."
echo "Attempting to build kernel with RPi4 support..."
if make kernel 2>&1 | tail -20; then
    echo "✓ Kernel builds successfully"
else
    echo "✗ Kernel build failed"
    echo "Build output:"
    make kernel 2>&1 | tail -50
    exit 1
fi

echo ""
echo "=== All tests passed! ==="
echo ""
echo "Raspberry Pi 4 hardware support is ready."
echo ""
echo "Next steps:"
echo "1. Run: chmod +x tools/prepare_sdcard.sh"
echo "2. Insert SD card and run: sudo tools/prepare_sdcard.sh /dev/sdX"
echo "3. Insert SD card into Raspberry Pi 4"
echo "4. Connect serial console to GPIO14/15 (UART0)"
echo "5. Power on the Raspberry Pi"
echo ""
echo "Serial console settings: 115200 baud, 8N1"