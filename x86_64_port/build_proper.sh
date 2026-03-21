#!/bin/bash
# Proper build script for AIiX x86_64 kernel

set -e

echo "=== Building AIiX x86_64 Kernel ==="

# Clean previous build
echo "Cleaning..."
cargo +nightly clean

# Build kernel
echo "Compiling kernel..."
cargo +nightly build --target x86_64-unknown-none --release

# Create output directory
mkdir -p build

# Extract object files from archive
echo "Extracting object files..."
cd target/x86_64-unknown-none/release
ar x libkernel.a
cd ../../..

# Create linker script
echo "Creating linker script..."
cat > build/linker.ld << 'EOF'
/* Linker script for x86_64 kernel */
OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)
ENTRY(_start)

/* Load at 1MB */
. = 0x100000;

SECTIONS
{
    .multiboot_header : {
        *(.multiboot_header)
    }
    
    .text : {
        *(.text .text.*)
    }
    
    .rodata : {
        *(.rodata .rodata.*)
    }
    
    .data : {
        *(.data .data.*)
    }
    
    .bss : {
        *(COMMON)
        *(.bss .bss.*)
    }
    
    /DISCARD/ : {
        *(.comment)
        *(.note.*)
        *(.eh_frame)
    }
}
EOF

# Link kernel
echo "Linking kernel..."
ld -n -T build/linker.ld -o build/kernel.elf \
    target/x86_64-unknown-none/release/*.o

echo ""
echo "=== Build Complete ==="
echo "Kernel ELF: build/kernel.elf"
echo "Size: $(stat -c%s build/kernel.elf 2>/dev/null || echo "unknown") bytes"
echo ""
echo "To create ISO: ./create_iso.sh"

echo ""
echo "=== Build Complete ==="
echo "Kernel ELF: build/kernel.elf"
echo "Size: $(stat -c%s build/kernel.elf 2>/dev/null || echo "unknown") bytes"
echo ""
echo "To create ISO: ./create_iso.sh"
echo "To test directly: ./test_elf.sh"