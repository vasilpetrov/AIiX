#!/bin/bash
# Create a bootable UEFI disk image

set -e

# Create a 64MB disk image
dd if=/dev/zero of=uefi_boot.img bs=1M count=64

# Create FAT32 filesystem
mkfs.fat -F32 uefi_boot.img

# Create mount point and mount
mkdir -p mnt
sudo mount -o loop uefi_boot.img mnt

# Create UEFI boot directory structure
sudo mkdir -p mnt/EFI/BOOT

# Copy our UEFI bootloader (rename to BOOTX64.EFI)
sudo cp target/x86_64-unknown-uefi/release/aix-uefi-boot.efi mnt/EFI/BOOT/BOOTX64.EFI

# Unmount
sudo umount mnt
rmdir mnt

echo "Created uefi_boot.img with UEFI bootloader"