#!/bin/bash
# Create a bootable UEFI disk image without mounting

set -e

# Create a 64MB disk image
dd if=/dev/zero of=uefi_boot.img bs=1M count=64

# Create FAT32 filesystem
mkfs.fat -F32 uefi_boot.img

# Use mcopy to copy files without mounting
mmd -i uefi_boot.img ::/EFI
mmd -i uefi_boot.img ::/EFI/BOOT
mcopy -i uefi_boot.img target/x86_64-unknown-uefi/release/aix-uefi-boot.efi ::/EFI/BOOT/BOOTX64.EFI

echo "Created uefi_boot.img with UEFI bootloader"