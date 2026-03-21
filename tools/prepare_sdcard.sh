#!/bin/bash
# SD card preparation script for Raspberry Pi 4
# Usage: ./prepare_sdcard.sh /dev/sdX

set -e

if [ $# -ne 1 ]; then
    echo "Usage: $0 /dev/sdX"
    echo "Example: $0 /dev/sdb"
    echo "WARNING: This will erase all data on the specified device!"
    exit 1
fi

DEVICE="$1"

# Check if device exists
if [ ! -b "$DEVICE" ]; then
    echo "Error: $DEVICE is not a block device"
    exit 1
fi

# Check if running as root
if [ "$EUID" -ne 0 ]; then
    echo "Please run as root (use sudo)"
    exit 1
fi

echo "=== Preparing SD card for Raspberry Pi 4 ==="
echo "Target device: $DEVICE"
echo "WARNING: This will erase all data on $DEVICE!"
read -p "Are you sure? (y/N): " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "Aborted."
    exit 1
fi

# Unmount any mounted partitions
echo "Unmounting partitions..."
for partition in "${DEVICE}"*; do
    if mount | grep -q "$partition"; then
        umount "$partition" 2>/dev/null || true
    fi
done

# Create GPT partition table
echo "Creating GPT partition table..."
parted "$DEVICE" --script mklabel gpt

# Create boot partition (FAT32, 256MB)
echo "Creating boot partition..."
parted "$DEVICE" --script mkpart primary fat32 1MiB 257MiB
parted "$DEVICE" --script set 1 esp on

# Create root partition (ext4, rest of disk)
echo "Creating root partition..."
parted "$DEVICE" --script mkpart primary ext4 257MiB 100%

# Format partitions
echo "Formatting partitions..."
mkfs.fat -F 32 -n BOOT "${DEVICE}1"
mkfs.ext4 -L ROOT "${DEVICE}2"

# Mount partitions
echo "Mounting partitions..."
BOOT_MOUNT=$(mktemp -d)
ROOT_MOUNT=$(mktemp -d)

mount "${DEVICE}1" "$BOOT_MOUNT"
mount "${DEVICE}2" "$ROOT_MOUNT"

# Copy boot files
echo "Copying boot files..."
cp boot/config.txt "$BOOT_MOUNT/"
cp boot/cmdline.txt "$BOOT_MOUNT/" 2>/dev/null || true

# Create firmware directory and copy firmware files if available
FIRMWARE_SRC="/lib/firmware/raspberrypi/boot"
if [ -d "$FIRMWARE_SRC" ]; then
    echo "Copying firmware files..."
    cp "$FIRMWARE_SRC"/{bootcode.bin,fixup*.dat,start*.elf,bcm2711-rpi-4-b.dtb} "$BOOT_MOUNT/" 2>/dev/null || true
else
    echo "Warning: Firmware files not found in $FIRMWARE_SRC"
    echo "You may need to download them from:"
    echo "https://github.com/raspberrypi/firmware/tree/master/boot"
fi

# Copy kernel image
echo "Copying kernel image..."
if [ -f "target/aarch64-unknown-none/release/kernel" ]; then
    cp target/aarch64-unknown-none/release/kernel "$BOOT_MOUNT/kernel8.img"
elif [ -f "kernel8.img" ]; then
    cp kernel8.img "$BOOT_MOUNT/"
else
    echo "Error: Kernel image not found!"
    echo "Build the kernel first with: make kernel"
    exit 1
fi

# Copy device tree blob if available
if [ -f "target/aarch64-unknown-none/release/kernel.dtb" ]; then
    cp target/aarch64-unknown-none/release/kernel.dtb "$BOOT_MOUNT/"
fi

# Create initramfs directory structure
echo "Creating initramfs structure..."
mkdir -p "$ROOT_MOUNT/bin"
mkdir -p "$ROOT_MOUNT/etc"
mkdir -p "$ROOT_MOUNT/dev"
mkdir -p "$ROOT_MOUNT/proc"
mkdir -p "$ROOT_MOUNT/sys"
mkdir -p "$ROOT_MOUNT/tmp"
mkdir -p "$ROOT_MOUNT/var/log"

# Copy userspace binaries if available
echo "Copying userspace binaries..."
if [ -d "target/aarch64-unknown-none/release/userspace" ]; then
    cp target/aarch64-unknown-none/release/userspace/* "$ROOT_MOUNT/bin/" 2>/dev/null || true
fi

# Create basic init script
echo "Creating init script..."
cat > "$ROOT_MOUNT/init" << 'EOF'
#!/bin/sh
# Minimal init script for AIiX microkernel OS

export PATH=/bin:/sbin:/usr/bin:/usr/sbin
export HOME=/root
export TERM=linux

mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev

echo "AIiX Microkernel OS starting..."

# Start shell
if [ -x /bin/shell ]; then
    exec /bin/shell
else
    echo "No shell found, dropping to emergency console"
    exec sh
fi
EOF

chmod +x "$ROOT_MOUNT/init"

# Create fstab
echo "Creating fstab..."
cat > "$ROOT_MOUNT/etc/fstab" << EOF
# <file system> <mount point>   <type>  <options>       <dump>  <pass>
/dev/mmcblk0p2  /               ext4    defaults,noatime  0       1
/dev/mmcblk0p1  /boot           vfat    defaults          0       2
proc            /proc           proc    defaults          0       0
sysfs           /sys            sysfs   defaults          0       0
devtmpfs        /dev            devtmpfs defaults         0       0
tmpfs           /tmp            tmpfs   defaults          0       0
EOF

# Cleanup
echo "Unmounting partitions..."
umount "$BOOT_MOUNT"
umount "$ROOT_MOUNT"

rmdir "$BOOT_MOUNT"
rmdir "$ROOT_MOUNT"

echo "=== SD card preparation complete ==="
echo "Device: $DEVICE"
echo "Partitions:"
echo "  ${DEVICE}1 - BOOT (FAT32)"
echo "  ${DEVICE}2 - ROOT (ext4)"
echo ""
echo "To boot Raspberry Pi 4:"
echo "1. Insert SD card into Raspberry Pi 4"
echo "2. Connect serial console to GPIO14/15 (UART0)"
echo "3. Power on the Raspberry Pi"
echo ""
echo "Serial console settings: 115200 baud, 8N1"