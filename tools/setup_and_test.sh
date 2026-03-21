#!/bin/bash
# Complete setup and test script for AIiX microkernel OS
# This script sets up the environment, builds the OS, and runs it in QEMU

set -e

echo "=== AIiX Microkernel OS - Complete Test Setup ==="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${GREEN}[✓]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[!]${NC} $1"
}

print_error() {
    echo -e "${RED}[✗]${NC} $1"
}

# Step 1: Check and install dependencies
echo "1. Checking dependencies..."

check_dependency() {
    if command -v $1 &> /dev/null; then
        print_status "$1 is installed"
        return 0
    else
        print_warning "$1 is not installed"
        return 1
    fi
}

# Check Rust
if ! check_dependency "rustc"; then
    print_error "Rust is required. Install with: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# Check Cargo
if ! check_dependency "cargo"; then
    print_error "Cargo is required"
    exit 1
fi

# Check QEMU
QEMU_CMD=""
if check_dependency "qemu-system-aarch64"; then
    QEMU_CMD="qemu-system-aarch64"
elif check_dependency "qemu-system-arm"; then
    QEMU_CMD="qemu-system-arm"
    print_warning "Using qemu-system-arm (may have limited features)"
else
    print_warning "QEMU not found. Attempting to install..."
    
    # Try to install QEMU based on distro
    if command -v apt &> /dev/null; then
        sudo apt update
        sudo apt install -y qemu-system-arm qemu-system-aarch64
        QEMU_CMD="qemu-system-aarch64"
    elif command -v dnf &> /dev/null; then
        sudo dnf install -y qemu-system-aarch64
        QEMU_CMD="qemu-system-aarch64"
    elif command -v pacman &> /dev/null; then
        sudo pacman -S qemu-system-aarch64
        QEMU_CMD="qemu-system-aarch64"
    else
        print_error "Cannot install QEMU automatically. Please install manually."
        print_error "Ubuntu/Debian: sudo apt install qemu-system-arm"
        print_error "Fedora: sudo dnf install qemu-system-aarch64"
        print_error "Arch: sudo pacman -S qemu-system-aarch64"
        exit 1
    fi
fi

# Check other tools
check_dependency "make" || print_warning "Make not found (some features may not work)"
check_dependency "python3" || print_warning "Python3 not found (some tools may not work)"

echo ""

# Step 2: Setup Rust toolchain
echo "2. Setting up Rust toolchain..."

# Check for nightly Rust
if rustc --version | grep -q nightly; then
    print_status "Rust nightly is installed"
else
    print_warning "Rust nightly is recommended for this project"
    print_warning "Install with: rustup install nightly"
    print_warning "Set as default: rustup default nightly"
fi

# Check for aarch64 target
if rustup target list | grep -q "aarch64-unknown-none (installed)"; then
    print_status "aarch64-unknown-none target is installed"
else
    print_warning "Adding aarch64-unknown-none target..."
    rustup target add aarch64-unknown-none
fi

echo ""

# Step 3: Build the system
echo "3. Building AIiX microkernel OS..."

# Clean previous builds
print_status "Cleaning previous builds..."
cargo clean 2>/dev/null || true

# Build kernel
print_status "Building kernel..."
if cargo build --target aarch64-unknown-none --release 2>&1 | tail -20; then
    print_status "Kernel built successfully"
else
    print_error "Kernel build failed"
    exit 1
fi

# Build userspace
print_status "Building userspace applications..."
for dir in userspace/init userspace/shell drivers/uart-driver drivers/virtio-net-driver drivers/virtio-blk-driver; do
    if [ -d "$dir" ]; then
        echo "  Building $dir..."
        (cd "$dir" && cargo build --target aarch64-unknown-none --release 2>/dev/null || print_warning "Failed to build $dir")
    fi
done

echo ""

# Step 4: Create disk image
echo "4. Creating disk image..."

if [ -f "tools/mkbootimg.py" ]; then
    print_status "Creating bootable disk image..."
    
    # Get paths to binaries
    KERNEL="target/aarch64-unknown-none/release/kernel"
    INIT="userspace/init/target/aarch64-unknown-none/release/init"
    SHELL="userspace/shell/target/aarch64-unknown-none/release/shell"
    UART_DRIVER="drivers/uart-driver/target/aarch64-unknown-none/release/uart-driver"
    NET_DRIVER="drivers/virtio-net-driver/target/aarch64-unknown-none/release/virtio-net-driver"
    BLK_DRIVER="drivers/virtio-blk-driver/target/aarch64-unknown-none/release/virtio-blk-driver"
    
    # Check which files exist
    FILES=()
    [ -f "$KERNEL" ] && FILES+=("$KERNEL")
    [ -f "$INIT" ] && FILES+=("$INIT")
    [ -f "$SHELL" ] && FILES+=("$SHELL")
    [ -f "$UART_DRIVER" ] && FILES+=("$UART_DRIVER")
    [ -f "$NET_DRIVER" ] && FILES+=("$NET_DRIVER")
    [ -f "$BLK_DRIVER" ] && FILES+=("$BLK_DRIVER")
    
    if [ ${#FILES[@]} -gt 0 ]; then
        python3 tools/mkbootimg.py "${FILES[@]}" aiix.img 64 2>&1 | tail -10
        print_status "Disk image created: aiix.img"
    else
        print_warning "No binaries found to include in disk image"
    fi
else
    print_warning "mkbootimg.py not found, skipping disk image creation"
fi

echo ""

# Step 5: Test in QEMU
echo "5. Testing in QEMU..."

# Check if we have a disk image
if [ ! -f "aiix.img" ]; then
    print_warning "No disk image found, testing kernel directly"
    TEST_MODE="kernel"
else
    TEST_MODE="disk"
fi

# Determine QEMU machine type
print_status "Checking QEMU capabilities..."
QEMU_VERSION=$($QEMU_CMD --version 2>/dev/null | head -1 || echo "Unknown")

# Try to detect available machine types
if echo "$QEMU_VERSION" | grep -q "6\." || echo "$QEMU_VERSION" | grep -q "7\." || echo "$QEMU_VERSION" | grep -q "8\."; then
    # Newer QEMU versions support Raspberry Pi 4
    MACHINE_TYPE="raspi4b"
    print_status "Using Raspberry Pi 4 machine type"
else
    # Fall back to generic virt machine
    MACHINE_TYPE="virt"
    print_warning "Using generic 'virt' machine type (Raspberry Pi 4 may not be supported)"
fi

# Create QEMU command
QEMU_ARGS="-machine $MACHINE_TYPE -cpu cortex-a72 -smp 4 -m 2G -nographic"

if [ "$TEST_MODE" = "disk" ]; then
    QEMU_ARGS="$QEMU_ARGS -drive file=aiix.img,format=raw,if=none,id=drive0 -device virtio-blk-device,drive=drive0"
else
    QEMU_ARGS="$QEMU_ARGS -kernel target/aarch64-unknown-none/release/kernel"
fi

# Add serial console
QEMU_ARGS="$QEMU_ARGS -serial mon:stdio"

# Add network if available
if [ -f "drivers/virtio-net-driver/target/aarch64-unknown-none/release/virtio-net-driver" ]; then
    QEMU_ARGS="$QEMU_ARGS -netdev user,id=net0 -device virtio-net-device,netdev=net0"
    print_status "Network enabled in QEMU"
fi

echo ""
echo "=== Ready to run AIiX in QEMU ==="
echo ""
echo "QEMU command:"
echo "  $QEMU_CMD $QEMU_ARGS"
echo ""
echo "Test options:"
echo "  1. Run with Makefile: make run"
echo "  2. Run with this script: $QEMU_CMD $QEMU_ARGS"
echo "  3. Run Raspberry Pi 4 specific: ./tools/run_qemu_rpi4.sh"
echo ""
echo "Expected behavior:"
echo "  - QEMU will start and show boot messages"
echo "  - Kernel should initialize hardware"
echo "  - Serial console should be available"
echo "  - Shell should start if userspace is built"
echo ""
echo "To exit QEMU: Press Ctrl+A then X"
echo ""

# Ask if user wants to run QEMU now
read -p "Do you want to run QEMU now? (y/N): " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    echo "Starting QEMU..."
    echo "================================================"
    $QEMU_CMD $QEMU_ARGS
else
    echo ""
    echo "You can run QEMU later with:"
    echo "  $QEMU_CMD $QEMU_ARGS"
    echo ""
    echo "Or use the Makefile:"
    echo "  make run      # Run with disk image"
    echo "  make debug    # Run with GDB stub (port 1234)"
    echo ""
    echo "For Raspberry Pi 4 specific testing:"
    echo "  ./tools/run_qemu_rpi4.sh"
fi

echo ""
echo "=== Setup Complete ==="
echo ""
echo "Next steps:"
echo "  1. Test HDMI output (requires real Raspberry Pi 4 hardware)"
echo "  2. Run network tests: make network-test"
echo "  3. Run all tests: make test"
echo "  4. Check hardware support: ./tools/test_rpi4.sh"
echo "  5. Check HDMI support: ./tools/test_hdmi.sh"