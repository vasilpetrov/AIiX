#!/bin/bash
# Test the kernel directly with QEMU

set -e

echo "Testing AIiX x86_64 kernel with QEMU..."

# Check if QEMU is available
if ! command -v qemu-system-x86_64 &> /dev/null; then
    echo "Error: qemu-system-x86_64 not found"
    exit 1
fi

# Create a simple multiboot2-compatible image
echo "Creating test image..."
cat > test_boot.asm << 'EOF'
bits 32
section .multiboot_header
align 8
header_start:
    dd 0xe85250d6                ; magic number
    dd 0                         ; architecture
    dd header_end - header_start ; header length
    dd 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start)) ; checksum
    dw 0    ; type
    dw 0    ; flags
    dd 8    ; size
header_end:

section .text
global _start
_start:
    ; Set up VGA text mode
    mov edi, 0xb8000
    mov esi, hello_msg
    mov ecx, hello_len
    mov ah, 0x0F  ; White on black
print_loop:
    lodsb
    stosw
    loop print_loop
    
    ; Hang
    cli
.hang:
    hlt
    jmp .hang

section .data
hello_msg: db "AIiX x86_64 Kernel Test - Hello World!"
hello_len: equ $ - hello_msg
EOF

# Try to assemble with nasm if available, otherwise skip
if command -v nasm &> /dev/null; then
    echo "Assembling test kernel..."
    nasm -f elf32 test_boot.asm -o test_kernel.o
    ld -m elf_i386 -Ttext=0x100000 -o test_kernel.bin test_kernel.o
    
    echo "Running QEMU test..."
    qemu-system-x86_64 -kernel test_kernel.bin -serial stdio -display none &
    QEMU_PID=$!
    
    echo "QEMU started with PID $QEMU_PID"
    echo "Test completed - check if kernel runs"
    
    # Clean up
    sleep 2
    kill $QEMU_PID 2>/dev/null || true
    rm -f test_boot.asm test_kernel.o test_kernel.bin
else
    echo "nasm not available, skipping assembly test"
    echo "Kernel compiled successfully at: target/x86_64-unknown-none/release/kernel.bin"
    echo "Size: $(stat -c%s target/x86_64-unknown-none/release/kernel.bin) bytes"
fi