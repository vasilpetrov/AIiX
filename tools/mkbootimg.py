#!/usr/bin/env python3
"""
AIiX Boot Image Creator

Creates a bootable disk image for ARM64 with:
1. GPT partition table
2. Kernel binary
3. Initramfs with userspace programs
4. Device tree blob (if provided)
"""

import struct
import os
import sys
import subprocess
import tempfile
import shutil
from pathlib import Path

# GPT partition constants
GPT_HEADER_SIZE = 92
GPT_ENTRY_SIZE = 128
GPT_ENTRIES = 128
SECTOR_SIZE = 512
GPT_HEADER_LBA = 1
GPT_ENTRIES_LBA = 2

# Partition types
PARTITION_TYPE_EFI = "C12A7328-F81F-11D2-BA4B-00A0C93EC93B"
PARTITION_TYPE_LINUX = "0FC63DAF-8483-4772-8E79-3D69D8477DE4"

def create_gpt_header(disk_size_sectors, partition_entries):
    """Create GPT header"""
    header = bytearray(92)
    
    # Signature
    header[0:8] = b"EFI PART"
    
    # Revision (1.0)
    header[8:12] = struct.pack("<I", 0x00010000)
    
    # Header size (92 bytes)
    header[12:16] = struct.pack("<I", 92)
    
    # CRC32 (calculated later)
    header[16:20] = b"\x00" * 4
    
    # Reserved
    header[20:24] = b"\x00" * 4
    
    # Current LBA (1)
    header[24:32] = struct.pack("<Q", 1)
    
    # Backup LBA (last sector)
    header[32:40] = struct.pack("<Q", disk_size_sectors - 1)
    
    # First usable LBA (after GPT structures)
    first_usable = GPT_HEADER_LBA + GPT_ENTRIES_LBA + (GPT_ENTRIES * GPT_ENTRY_SIZE // SECTOR_SIZE)
    header[40:48] = struct.pack("<Q", first_usable)
    
    # Last usable LBA (before backup GPT)
    last_usable = disk_size_sectors - 1 - first_usable
    header[48:56] = struct.pack("<Q", last_usable)
    
    # Disk GUID (random)
    header[56:72] = os.urandom(16)
    
    # Partition entries LBA (2)
    header[72:80] = struct.pack("<Q", GPT_ENTRIES_LBA)
    
    # Number of partition entries (128)
    header[80:84] = struct.pack("<I", GPT_ENTRIES)
    
    # Size of partition entry (128 bytes)
    header[84:88] = struct.pack("<I", GPT_ENTRY_SIZE)
    
    # CRC32 of partition entries (calculated later)
    header[88:92] = b"\x00" * 4
    
    return header

def create_gpt_partition_entry(part_type, part_guid, first_lba, last_lba, name):
    """Create GPT partition entry"""
    entry = bytearray(128)
    
    # Partition type GUID
    entry[0:16] = bytes.fromhex(part_type.replace("-", ""))
    
    # Unique partition GUID
    entry[16:32] = bytes.fromhex(part_guid.replace("-", ""))
    
    # First LBA
    entry[32:40] = struct.pack("<Q", first_lba)
    
    # Last Lba
    entry[40:48] = struct.pack("<Q", last_lba)
    
    # Attributes (0 for now)
    entry[48:56] = b"\x00" * 8
    
    # Partition name (UTF-16LE)
    name_utf16 = name.encode("utf-16le")
    entry[56:56+len(name_utf16)] = name_utf16
    
    return entry

def create_mbr():
    """Create protective MBR"""
    mbr = bytearray(512)
    
    # Boot signature
    mbr[510:512] = b"\x55\xAA"
    
    # Protective MBR partition entry
    # Boot indicator (0x80 = bootable, 0x00 = not bootable)
    mbr[446] = 0x00
    
    # Starting CHS (0,0,2)
    mbr[447:450] = b"\x00\x02\x00"
    
    # Partition type (0xEE = GPT protective)
    mbr[450] = 0xEE
    
    # Ending CHS (1023,255,63)
    mbr[451:454] = b"\xFF\xFF\xFF"
    
    # Starting LBA (1)
    mbr[454:458] = struct.pack("<I", 1)
    
    # Size in sectors (0xFFFFFFFF = maximum)
    mbr[458:462] = b"\xFF\xFF\xFF\xFF"
    
    return mbr

def create_initramfs(init_binary, shell_binary, uart_driver_binary, net_driver_binary, blk_driver_binary, output_path):
    """Create a simple initramfs CPIO archive"""
    import io
    
    # CPIO newc format
    cpio_data = io.BytesIO()
    
    def add_file(name, content, mode=0o100755):
        """Add a file to CPIO archive"""
        # CPIO header
        header = struct.pack(
            "6s8s8s8s8s8s8s8s8s8s8s8s",
            b"070701",  # magic
            format(0, "08x").encode(),  # inode
            format(mode, "08x").encode(),  # mode
            format(0, "08x").encode(),  # uid
            format(0, "08x").encode(),  # gid
            format(0, "08x").encode(),  # nlink
            format(0, "08x").encode(),  # mtime
            format(len(content), "08x").encode(),  # filesize
            format(0, "08x").encode(),  # devmajor
            format(0, "08x").encode(),  # devminor
            format(0, "08x").encode(),  # rdevmajor
            format(0, "08x").encode(),  # rdevminor
            format(len(name) + 1, "08x").encode(),  # namesize
            format(0, "08x").encode(),  # check
        )
        
        cpio_data.write(header)
        cpio_data.write(name.encode() + b"\x00")
        
        # Pad to 4-byte boundary
        padding = (4 - (cpio_data.tell() % 4)) % 4
        cpio_data.write(b"\x00" * padding)
        
        cpio_data.write(content)
        
        # Pad to 4-byte boundary
        padding = (4 - (cpio_data.tell() % 4)) % 4
        cpio_data.write(b"\x00" * padding)
    
    # Add init binary
    with open(init_binary, "rb") as f:
        init_content = f.read()
    add_file("init", init_content)
    
    # Add shell binary
    with open(shell_binary, "rb") as f:
        shell_content = f.read()
    add_file("bin/shell", shell_content)
    
    # Add UART driver binary
    with open(uart_driver_binary, "rb") as f:
        uart_driver_content = f.read()
    add_file("bin/uartd", uart_driver_content)
    
    # Add network driver binary
    with open(net_driver_binary, "rb") as f:
        net_driver_content = f.read()
    add_file("bin/netd", net_driver_content)
    
    # Add block driver binary
    with open(blk_driver_binary, "rb") as f:
        blk_driver_content = f.read()
    add_file("bin/blkd", blk_driver_content)
    
    # Add directories
    add_file("bin", b"", mode=0o40755)
    add_file("dev", b"", mode=0o40755)
    add_file("proc", b"", mode=0o40755)
    add_file("sys", b"", mode=0o40755)
    add_file("tmp", b"", mode=0o41777)
    
    # Trailer
    add_file("TRAILER!!!", b"")
    
    with open(output_path, "wb") as f:
        f.write(cpio_data.getvalue())

def create_disk_image(kernel_path, init_path, shell_path, uart_driver_path, net_driver_path, blk_driver_path, output_path, disk_size_mb=64):
    """Create complete bootable disk image"""
    
    disk_size_sectors = (disk_size_mb * 1024 * 1024) // SECTOR_SIZE
    
    print(f"Creating disk image: {output_path}")
    print(f"Disk size: {disk_size_mb}MB ({disk_size_sectors} sectors)")
    
    # Create temporary directory
    with tempfile.TemporaryDirectory() as tmpdir:
        tmpdir = Path(tmpdir)
        
        # Create initramfs
        initramfs_path = tmpdir / "initramfs.cpio"
        print(f"Creating initramfs at {initramfs_path}")
        create_initramfs(init_path, shell_path, uart_driver_path, net_driver_path, blk_driver_path, initramfs_path)
        
        # Read kernel and initramfs
        with open(kernel_path, "rb") as f:
            kernel_data = f.read()
        
        with open(initramfs_path, "rb") as f:
            initramfs_data = f.read()
        
        # Calculate partition sizes
        kernel_size = len(kernel_data)
        initramfs_size = len(initramfs_data)
        
        # Align to sector boundaries
        kernel_sectors = (kernel_size + SECTOR_SIZE - 1) // SECTOR_SIZE
        initramfs_sectors = (initramfs_size + SECTOR_SIZE - 1) // SECTOR_SIZE
        
        # Partition layout
        # GPT structures take up first 34 sectors
        first_usable = 34
        
        # Kernel partition (starts at sector 2048 for alignment)
        kernel_start = 2048
        kernel_end = kernel_start + kernel_sectors - 1
        
        # Initramfs partition (after kernel)
        initramfs_start = kernel_end + 1
        initramfs_end = initramfs_start + initramfs_sectors - 1
        
        print(f"Kernel partition: sectors {kernel_start}-{kernel_end} ({kernel_sectors} sectors)")
        print(f"Initramfs partition: sectors {initramfs_start}-{initramfs_end} ({initramfs_sectors} sectors)")
        
        # Create disk image
        with open(output_path, "wb") as f:
            # Write MBR
            mbr = create_mbr()
            f.write(mbr)
            
            # Skip to GPT header (sector 1)
            f.seek(SECTOR_SIZE)
            
            # Create GPT structures
            partitions = []
            
            # Kernel partition
            kernel_guid = "12345678-1234-1234-1234-123456789ABC"
            partitions.append(create_gpt_partition_entry(
                PARTITION_TYPE_LINUX,
                kernel_guid,
                kernel_start,
                kernel_end,
                "AIiX Kernel"
            ))
            
            # Initramfs partition
            initramfs_guid = "87654321-4321-4321-4321-210987654321"
            partitions.append(create_gpt_partition_entry(
                PARTITION_TYPE_LINUX,
                initramfs_guid,
                initramfs_start,
                initramfs_end,
                "AIiX Initramfs"
            ))
            
            # Create partition entries array
            partition_entries = bytearray()
            for part in partitions:
                partition_entries.extend(part)
            
            # Pad to full partition entries size
            entries_needed = GPT_ENTRIES * GPT_ENTRY_SIZE
            if len(partition_entries) < entries_needed:
                partition_entries.extend(b"\x00" * (entries_needed - len(partition_entries)))
            
            # Write partition entries
            f.write(partition_entries)
            
            # Create and write GPT header
            gpt_header = create_gpt_header(disk_size_sectors, partition_entries)
            
            # Calculate CRC32 of partition entries (simple placeholder)
            # In real implementation, use zlib.crc32
            entries_crc = 0x12345678  # Placeholder
            gpt_header[88:92] = struct.pack("<I", entries_crc)
            
            # Calculate CRC32 of header (placeholder)
            header_crc = 0x87654321  # Placeholder
            gpt_header[16:20] = struct.pack("<I", header_crc)
            
            # Write GPT header at sector 1
            f.seek(SECTOR_SIZE)
            f.write(gpt_header)
            
            # Write kernel partition
            f.seek(kernel_start * SECTOR_SIZE)
            f.write(kernel_data)
            
            # Pad kernel partition
            kernel_padding = kernel_sectors * SECTOR_SIZE - kernel_size
            if kernel_padding > 0:
                f.write(b"\x00" * kernel_padding)
            
            # Write initramfs partition
            f.seek(initramfs_start * SECTOR_SIZE)
            f.write(initramfs_data)
            
            # Pad initramfs partition
            initramfs_padding = initramfs_sectors * SECTOR_SIZE - initramfs_size
            if initramfs_padding > 0:
                f.write(b"\x00" * initramfs_padding)
            
            # Write backup GPT structures at end of disk
            # Backup partition entries
            backup_entries_start = disk_size_sectors - 1 - (GPT_ENTRIES * GPT_ENTRY_SIZE // SECTOR_SIZE)
            f.seek(backup_entries_start * SECTOR_SIZE)
            f.write(partition_entries)
            
            # Backup GPT header
            backup_header = gpt_header.copy()
            # Update current/backup LBA
            backup_header[24:32] = struct.pack("<Q", disk_size_sectors - 1)  # Current LBA
            backup_header[32:40] = struct.pack("<Q", 1)  # Backup LBA
            backup_header[72:80] = struct.pack("<Q", backup_entries_start)  # Partition entries LBA
            
            # Recalculate CRC (placeholder)
            backup_header[16:20] = struct.pack("<I", 0xABCDEF01)
            
            f.seek((disk_size_sectors - 1) * SECTOR_SIZE)
            f.write(backup_header)
            
            # Truncate to exact size
            f.truncate(disk_size_sectors * SECTOR_SIZE)
    
    print(f"Disk image created: {output_path}")
    print(f"Kernel size: {kernel_size / 1024:.1f} KB")
    print(f"Initramfs size: {initramfs_size / 1024:.1f} KB")

def main():
    if len(sys.argv) != 9:
        print("Usage: mkbootimg.py <kernel> <init> <shell> <uart_driver> <net_driver> <blk_driver> <output> <size_mb>")
        sys.exit(1)
    
    kernel_path = sys.argv[1]
    init_path = sys.argv[2]
    shell_path = sys.argv[3]
    uart_driver_path = sys.argv[4]
    net_driver_path = sys.argv[5]
    blk_driver_path = sys.argv[6]
    output_path = sys.argv[7]
    
    try:
        size_mb = int(sys.argv[8])
    except ValueError:
        print("Error: size_mb must be an integer")
        sys.exit(1)
    
    # Check input files
    for path in [kernel_path, init_path, shell_path, uart_driver_path, net_driver_path, blk_driver_path]:
        if not os.path.exists(path):
            print(f"Error: File not found: {path}")
            sys.exit(1)
    
    create_disk_image(kernel_path, init_path, shell_path, uart_driver_path, net_driver_path, blk_driver_path, output_path, size_mb)

if __name__ == "__main__":
    main()