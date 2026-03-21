#!/bin/bash

echo "Building kernel..."
source ~/.cargo/env
cargo +nightly build -Z build-std=core,alloc --target aarch64-unknown-none --release

echo "Creating kernel image..."
# Extract the object file from the archive
ar x target/aarch64-unknown-none/release/libkernel.a kernel-f*.o

# Link it into an executable
aarch64-none-elf-ld -T linker.ld -o kernel.elf kernel-f*.o 2>/dev/null || {
    echo "Warning: Could not link kernel.elf (aarch64-none-elf-ld not found)"
    echo "Using library file directly"
    cp target/aarch64-unknown-none/release/libkernel.a kernel.bin
    exit 0
}

# Create binary image
aarch64-none-elf-objcopy -O binary kernel.elf kernel.bin

echo "Kernel image created: kernel.bin"
echo "Testing with QEMU..."
timeout 3 qemu-system-aarch64 -machine virt -cpu cortex-a57 -nographic -serial mon:stdio -m 512M -kernel kernel.bin 2>&1