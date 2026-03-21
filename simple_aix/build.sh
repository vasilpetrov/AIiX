#!/bin/bash

echo "=== Building Simple AIiX ==="

# Create .cargo/config.toml if it doesn't exist
mkdir -p .cargo
cat > .cargo/config.toml << 'EOF'
[build]
target = "aarch64-unknown-none"
rustflags = ["-C", "link-arg=-Tlinker.ld"]

[target.aarch64-unknown-none]
rustflags = [
    "-C", "link-arg=-Tlinker.ld",
    "-C", "link-arg=-nostartfiles",
    "-C", "link-arg=-nodefaultlibs",
    "-C", "link-arg=-nostdlib",
]

[unstable]
build-std = ["core", "alloc"]
build-std-features = ["compiler-builtins-mem"]
EOF

echo "Building kernel..."
source ~/.cargo/env
cargo +nightly build -Z build-std=core,alloc --target aarch64-unknown-none --release

if [ $? -eq 0 ]; then
    echo "✓ Build successful!"
    echo "Kernel: target/aarch64-unknown-none/release/libkernel.a"
    
    # Create a proper kernel image
    echo "Creating kernel image..."
    aarch64-none-elf-objcopy -O binary target/aarch64-unknown-none/release/libkernel.a kernel.bin 2>/dev/null || true
    
    if [ -f kernel.bin ]; then
        echo "✓ Kernel image: kernel.bin"
    else
        echo "⚠ Could not create kernel image (objcopy not found)"
        echo "Using library file instead"
    fi
else
    echo "✗ Build failed!"
    exit 1
fi