#!/bin/bash

set -e

echo "Building simple UART test..."
cd uart_debug_test

# Build the kernel
cargo build --target aarch64-unknown-none --release

echo "Testing in QEMU with semihosting (alternative output)..."
echo "If UART doesn't work, we'll use semihosting to exit"

# Create a simple assembly file that uses semihosting
cat > test_semihosting.S << 'EOF'
.section .text
.global _start

_start:
    // Use semihosting to write a message
    mov x0, #4      // SYS_WRITEC
    mov x1, #'H'    // Character 'H'
    hlt #0xF000     // Semihosting call
    
    mov x0, #4      // SYS_WRITEC
    mov x1, #'i'    // Character 'i'
    hlt #0xF000     // Semihosting call
    
    mov x0, #4      // SYS_WRITEC
    mov x1, #'\n'   // Newline
    hlt #0xF000     // Semihosting call
    
    // Exit via semihosting
    mov x0, #0x18   // SYS_EXIT
    mov x1, #0      // Exit code
    hlt #0xF000     // Semihosting call
EOF

# Assemble and test
aarch64-none-elf-as test_semihosting.S -o test_semihosting.o
aarch64-none-elf-ld test_semihosting.o -o test_semihosting.elf

echo "Running semihosting test..."
qemu-system-aarch64 -machine virt -cpu cortex-a57 -nographic -kernel test_semihosting.elf -semihosting 2>&1

echo ""
echo "Now testing our Rust kernel..."
timeout 3 qemu-system-aarch64 -machine virt -cpu cortex-a57 -nographic -serial mon:stdio -m 512M -kernel target/aarch64-unknown-none/release/libkernel.a 2>&1 | head -20

echo "Test complete!"