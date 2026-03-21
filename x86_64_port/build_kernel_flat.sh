#!/bin/bash
# Build kernel as flat binary for UEFI bootloader

set -e

# Build kernel library
echo "Building kernel library..."
cargo +nightly build --target x86_64-unknown-none --release

# Assemble UEFI boot code
echo "Assembling UEFI boot code..."
cd target/x86_64-unknown-none/release
nasm -f elf64 ../../../src/arch/x86_64/uefi_boot.asm -o uefi_boot.o

# Extract object files from kernel library
echo "Extracting object files..."
ar x libkernel.a

# Link with proper entry point
echo "Linking kernel..."
ld -n -T ../../../linker.ld -o kernel.elf uefi_boot.o kernel-*.o compiler_builtins-*.o

# Convert to flat binary
echo "Creating flat binary..."
objcopy -O binary kernel.elf kernel.flat

echo "Successfully built kernel.flat for UEFI bootloader"
echo "Size: $(stat -c%s kernel.flat) bytes"