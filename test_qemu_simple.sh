#!/bin/bash
# Simple test script to run QEMU

echo "=== Testing QEMU ==="
echo "Running QEMU command..."

qemu-system-x86_64 \
  -bios /usr/share/ovmf/OVMF.fd \
  -drive format=raw,file=uefi_direct_boot/uefi_boot.img \
  -net none \
  -serial mon:stdio \
  -nographic \
  -device isa-debug-exit,iobase=0x501,iosize=0x4 \
  -no-reboot

echo "QEMU exited with code: $?"