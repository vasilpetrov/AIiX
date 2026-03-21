use crate::fs::{FileSystemOps, File, FileMode, FileStat, DirEntry, FileType, SeekWhence, FsError};
use crate::driver::Driver;

const SECTOR_SIZE: usize = 512;
const CLUSTER_SIZE: usize = 4096;

#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
struct FatBootSector {
    jmp_boot: [u8; 3],
    oem_name: [u8; 8],
    bytes_per_sector: u16,
    sectors_per_cluster: u8,
    reserved_sector_count: u16,
    num_fats: u8,
    root_entry_count: u16,
    total_sectors_16: u16,
    media: u8,
    fat_size_16: u16,
    sectors_per_track: u16,
    num_heads: u16,
    hidden_sectors: u32,
    total_sectors_32: u32,
}

#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
struct Fat32BootSector {
    fat_size_32: u32,
    ext_flags: u16,
    fs_version: u16,
    root_cluster: u32,
    fs_info: u16,
    backup_boot_sector: u16,
    reserved: [u8; 12],
    drive_number: u8,
    reserved1: u8,
    boot_signature: u8,
    volume_id: u32,
    volume_label: [u8; 11],
    fs_type: [u8; 8],
}

#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
struct FatDirEntry {
    name: [u8; 11],
    attr: u8,
    nt_res: u8,
    crt_time_tenth: u8,
    crt_time: u16,
    crt_date: u16,
    lst_acc_date: u16,
    fst_clus_hi: u16,
    wrt_time: u16,
    wrt_date: u16,
    fst_clus_lo: u16,
    file_size: u32,
}

pub struct FatFileSystem {
    driver: Driver,
    boot_sector: FatBootSector,
    fat32_info: Option<Fat32BootSector>,
    fat_start: u64,
    data_start: u64,
    root_dir_start: u64,
    is_fat32: bool,
}

impl FatFileSystem {
    pub fn new(driver: Driver) -> Result<Self, FsError> {
        let mut boot_sector = FatBootSector {
            jmp_boot: [0; 3],
            oem_name: [0; 8],
            bytes_per_sector: 0,
            sectors_per_cluster: 0,
            reserved_sector_count: 0,
            num_fats: 0,
            root_entry_count: 0,
            total_sectors_16: 0,
            media: 0,
            fat_size_16: 0,
            sectors_per_track: 0,
            num_heads: 0,
            hidden_sectors: 0,
            total_sectors_32: 0,
        };
        
        let mut buffer = [0u8; SECTOR_SIZE];
        let read_result = driver.read_sector(0, &mut buffer);
        
        if read_result.is_err() {
            return Err(FsError::IoError);
        }
        
        unsafe {
            core::ptr::copy_nonoverlapping(
                buffer.as_ptr(),
                &mut boot_sector as *mut _ as *mut u8,
                core::mem::size_of::<FatBootSector>(),
            );
        }
        
        if boot_sector.bytes_per_sector != SECTOR_SIZE as u16 {
            return Err(FsError::IoError);
        }
        
        let is_fat32 = boot_sector.root_entry_count == 0;
        let fat_size = if is_fat32 {
            let mut fat32_info = Fat32BootSector {
                fat_size_32: 0,
                ext_flags: 0,
                fs_version: 0,
                root_cluster: 0,
                fs_info: 0,
                backup_boot_sector: 0,
                reserved: [0; 12],
                drive_number: 0,
                reserved1: 0,
                boot_signature: 0,
                volume_id: 0,
                volume_label: [0; 11],
                fs_type: [0; 8],
            };
            
            unsafe {
                core::ptr::copy_nonoverlapping(
                    buffer[36..].as_ptr(),
                    &mut fat32_info as *mut _ as *mut u8,
                    core::mem::size_of::<Fat32BootSector>(),
                );
            }
            
            Some(fat32_info)
        } else {
            None
        };
        
        let fat_start = boot_sector.reserved_sector_count as u64;
        let root_dir_sectors = ((boot_sector.root_entry_count as u32 * 32) + (boot_sector.bytes_per_sector as u32 - 1)) / boot_sector.bytes_per_sector as u32;
        let data_start = fat_start + (boot_sector.num_fats as u64 * boot_sector.fat_size_16 as u64) + root_dir_sectors as u64;
        
        let root_dir_start = if is_fat32 {
            let fat32_info = fat32_info.as_ref().unwrap();
            let root_cluster = fat32_info.root_cluster;
            Self::cluster_to_sector(&boot_sector, root_cluster)
        } else {
            fat_start + (boot_sector.num_fats as u64 * boot_sector.fat_size_16 as u64)
        };
        
        Ok(Self {
            driver,
            boot_sector,
            fat32_info,
            fat_start,
            data_start,
            root_dir_start,
            is_fat32,
        })
    }
    
    fn cluster_to_sector(boot_sector: &FatBootSector, cluster: u32) -> u64 {
        let first_data_sector = boot_sector.reserved_sector_count as u64 + 
            (boot_sector.num_fats as u64 * boot_sector.fat_size_16 as u64) +
            (((boot_sector.root_entry_count as u32 * 32) + (boot_sector.bytes_per_sector as u32 - 1)) / boot_sector.bytes_per_sector as u32) as u64;
        
        first_data_sector + ((cluster as u64 - 2) * boot_sector.sectors_per_cluster as u64)
    }
    
    fn read_fat_entry(&self, cluster: u32) -> Result<u32, FsError> {
        let fat_offset = cluster * 4;
        let sector = self.fat_start + (fat_offset / self.boot_sector.bytes_per_sector as u32) as u64;
        let offset = (fat_offset % self.boot_sector.bytes_per_sector as u32) as usize;
        
        let mut buffer = [0u8; SECTOR_SIZE];
        self.driver.read_sector(sector, &mut buffer)
            .map_err(|_| FsError::IoError)?;
        
        let entry = u32::from_le_bytes([
            buffer[offset],
            buffer[offset + 1],
            buffer[offset + 2],
            buffer[offset + 3],
        ]);
        
        Ok(entry & 0x0FFFFFFF)
    }
    
    fn find_file(&self, path: &str) -> Result<FatDirEntry, FsError> {
        let components: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        
        let mut current_cluster = if self.is_fat32 {
            self.fat32_info.as_ref().unwrap().root_cluster
        } else {
            0
        };
        
        for (i, component) in components.iter().enumerate() {
            let is_last = i == components.len() - 1;
            
            let entry = self.find_in_directory(current_cluster, component)?;
            
            if is_last {
                return Ok(entry);
            } else {
                let attr = entry.attr;
                if attr & 0x10 == 0 {
                    return Err(FsError::NotADirectory);
                }
                
                let cluster_hi = entry.fst_clus_hi as u32;
                let cluster_lo = entry.fst_clus_lo as u32;
                current_cluster = (cluster_hi << 16) | cluster_lo;
                
                if current_cluster == 0 {
                    return Err(FsError::NotFound);
                }
            }
        }
        
        Err(FsError::NotFound)
    }
    
    fn find_in_directory(&self, start_cluster: u32, name: &str) -> Result<FatDirEntry, FsError> {
        let mut current_cluster = start_cluster;
        let mut buffer = [0u8; SECTOR_SIZE];
        
        loop {
            let sector = if current_cluster == 0 && !self.is_fat32 {
                self.root_dir_start
            } else {
                Self::cluster_to_sector(&self.boot_sector, current_cluster)
            };
            
            self.driver.read_sector(sector, &mut buffer)
                .map_err(|_| FsError::IoError)?;
            
            for i in 0..16 {
                let offset = i * 32;
                if buffer[offset] == 0 {
                    return Err(FsError::NotFound);
                }
                
                if buffer[offset] == 0xE5 {
                    continue;
                }
                
                let entry = unsafe {
                    let mut entry = FatDirEntry {
                        name: [0; 11],
                        attr: 0,
                        nt_res: 0,
                        crt_time_tenth: 0,
                        crt_time: 0,
                        crt_date: 0,
                        lst_acc_date: 0,
                        fst_clus_hi: 0,
                        wrt_time: 0,
                        wrt_date: 0,
                        fst_clus_lo: 0,
                        file_size: 0,
                    };
                    
                    core::ptr::copy_nonoverlapping(
                        buffer[offset..].as_ptr(),
                        &mut entry as *mut _ as *mut u8,
                        core::mem::size_of::<FatDirEntry>(),
                    );
                    
                    entry
                };
                
                let entry_name = Self::format_name(&entry.name);
                if entry_name == name {
                    return Ok(entry);
                }
            }
            
            if current_cluster == 0 && !self.is_fat32 {
                break;
            }
            
            let next_cluster = self.read_fat_entry(current_cluster)?;
            if next_cluster >= 0x0FFFFFF8 {
                break;
            }
            
            current_cluster = next_cluster;
        }
        
        Err(FsError::NotFound)
    }
    
    fn format_name(raw_name: &[u8; 11]) -> String {
        let mut name = String::new();
        let mut extension = String::new();
        
        for &c in &raw_name[0..8] {
            if c == b' ' {
                break;
            }
            name.push(c as char);
        }
        
        for &c in &raw_name[8..11] {
            if c == b' ' {
                break;
            }
            extension.push(c as char);
        }
        
        if extension.is_empty() {
            name
        } else {
            format!("{}.{}", name, extension)
        }
    }
    
    fn read_cluster_chain(&self, start_cluster: u32, buffer: &mut [u8], offset: usize) -> Result<usize, FsError> {
        let mut current_cluster = start_cluster;
        let mut total_read = 0;
        let cluster_size = self.boot_sector.sectors_per_cluster as usize * SECTOR_SIZE;
        
        while current_cluster < 0x0FFFFFF8 && total_read < buffer.len() {
            let sector = Self::cluster_to_sector(&self.boot_sector, current_cluster);
            
            for sector_offset in 0..self.boot_sector.sectors_per_cluster {
                let mut sector_buffer = [0u8; SECTOR_SIZE];
                self.driver.read_sector(sector + sector_offset as u64, &mut sector_buffer)
                    .map_err(|_| FsError::IoError)?;
                
                let copy_start = total_read;
                let copy_end = (total_read + SECTOR_SIZE).min(buffer.len());
                let copy_len = copy_end - copy_start;
                
                if copy_len > 0 {
                    buffer[copy_start..copy_end].copy_from_slice(&sector_buffer[0..copy_len]);
                    total_read += copy_len;
                }
            }
            
            current_cluster = self.read_fat_entry(current_cluster)?;
        }
        
        Ok(total_read)
    }
    
    fn write_cluster_chain(&self, start_cluster: u32, data: &[u8]) -> Result<usize, FsError> {
        let mut current_cluster = start_cluster;
        let mut total_written = 0;
        let cluster_size = self.boot_sector.sectors_per_cluster as usize * SECTOR_SIZE;
        
        while current_cluster < 0x0FFFFFF8 && total_written < data.len() {
            let sector = Self::cluster_to_sector(&self.boot_sector, current_cluster);
            
            for sector_offset in 0..self.boot_sector.sectors_per_cluster {
                let sector_start = total_written + (sector_offset as usize * SECTOR_SIZE);
                let sector_end = sector_start + SECTOR_SIZE;
                let sector_len = if sector_end <= data.len() { SECTOR_SIZE } else { data.len() - sector_start };
                
                if sector_len > 0 {
                    let mut sector_buffer = [0u8; SECTOR_SIZE];
                    sector_buffer[0..sector_len].copy_from_slice(&data[sector_start..sector_start + sector_len]);
                    
                    // In a real implementation, we would write the sector
                    // self.driver.write_sector(sector + sector_offset as u64, &sector_buffer)
                    //     .map_err(|_| FsError::IoError)?;
                    
                    total_written += sector_len;
                }
                
                if sector_len < SECTOR_SIZE {
                    break;
                }
            }
            
            if total_written < data.len() {
                let next_cluster = self.allocate_cluster(current_cluster)?;
                current_cluster = next_cluster;
            }
        }
        
        Ok(total_written)
    }
    
    fn allocate_cluster(&self, previous_cluster: u32) -> Result<u32, FsError> {
        // Find free cluster in FAT
        let fat_size = if self.is_fat32 {
            self.fat32_info.as_ref().unwrap().fat_size_32
        } else {
            self.boot_sector.fat_size_16 as u32
        };
        
        let fat_sectors = fat_size as u64;
        
        for sector in 0..fat_sectors {
            let mut sector_buffer = [0u8; SECTOR_SIZE];
            self.driver.read_sector(self.fat_start + sector, &mut sector_buffer)
                .map_err(|_| FsError::IoError)?;
            
            for i in 0..(SECTOR_SIZE / 4) {
                let offset = i * 4;
                let entry = u32::from_le_bytes([
                    sector_buffer[offset],
                    sector_buffer[offset + 1],
                    sector_buffer[offset + 2],
                    sector_buffer[offset + 3],
                ]);
                
                if entry == 0 {
                    // Found free cluster
                    let cluster = ((sector * (SECTOR_SIZE as u64 / 4)) + i as u64) as u32;
                    
                    // Mark as end of chain
                    let new_entry = if self.is_fat32 { 0x0FFFFFF8 } else { 0xFFF8 };
                    let mut new_entry_bytes = new_entry.to_le_bytes();
                    
                    // Update FAT
                    sector_buffer[offset..offset + 4].copy_from_slice(&new_entry_bytes);
                    
                    // In a real implementation, we would write the sector back
                    // self.driver.write_sector(self.fat_start + sector, &sector_buffer)
                    //     .map_err(|_| FsError::IoError)?;
                    
                    // Update previous cluster to point to this one
                    self.update_fat_entry(previous_cluster, cluster)?;
                    
                    return Ok(cluster);
                }
            }
        }
        
        Err(FsError::NoSpace)
    }
    
    fn update_fat_entry(&self, cluster: u32, value: u32) -> Result<(), FsError> {
        let fat_offset = cluster * 4;
        let sector = self.fat_start + (fat_offset / self.boot_sector.bytes_per_sector as u32) as u64;
        let offset = (fat_offset % self.boot_sector.bytes_per_sector as u32) as usize;
        
        let mut buffer = [0u8; SECTOR_SIZE];
        self.driver.read_sector(sector, &mut buffer)
            .map_err(|_| FsError::IoError)?;
        
        let value_bytes = value.to_le_bytes();
        buffer[offset..offset + 4].copy_from_slice(&value_bytes);
        
        // In a real implementation, we would write the sector back
        // self.driver.write_sector(sector, &buffer)
        //     .map_err(|_| FsError::IoError)?;
        
        Ok(())
    }
}

impl FileSystemOps for FatFileSystem {
    fn mount(&mut self) -> Result<(), FsError> {
        info!("FAT filesystem mounted");
        Ok(())
    }
    
    fn unmount(&mut self) -> Result<(), FsError> {
        info!("FAT filesystem unmounted");
        Ok(())
    }
    
    fn open(&self, path: &str, mode: FileMode) -> Result<File, FsError> {
        let entry = self.find_file(path)?;
        
        let attr = entry.attr;
        let is_directory = attr & 0x10 != 0;
        
        if is_directory && mode.write {
            return Err(FsError::PermissionDenied);
        }
        
        let cluster_hi = entry.fst_clus_hi as u32;
        let cluster_lo = entry.fst_clus_lo as u32;
        let start_cluster = (cluster_hi << 16) | cluster_lo;
        
        Ok(File {
            inode: start_cluster as u64,
            size: entry.file_size as u64,
            offset: 0,
            mode,
        })
    }
    
    fn close(&self, _file: &File) -> Result<(), FsError> {
        Ok(())
    }
    
    fn read(&self, file: &mut File, buffer: &mut [u8]) -> Result<usize, FsError> {
        if !file.mode.read {
            return Err(FsError::PermissionDenied);
        }
        
        let bytes_to_read = buffer.len().min((file.size - file.offset) as usize);
        if bytes_to_read == 0 {
            return Ok(0);
        }
        
        let start_cluster = file.inode as u32;
        let cluster_size = self.boot_sector.sectors_per_cluster as usize * SECTOR_SIZE;
        
        let mut current_cluster = start_cluster;
        let mut cluster_offset = (file.offset as usize / cluster_size) as u32;
        
        for _ in 0..cluster_offset {
            current_cluster = self.read_fat_entry(current_cluster)?;
            if current_cluster >= 0x0FFFFFF8 {
                return Ok(0);
            }
        }
        
        let offset_in_cluster = file.offset as usize % cluster_size;
        let mut temp_buffer = vec![0u8; cluster_size];
        
        let read_result = self.read_cluster_chain(current_cluster, &mut temp_buffer, 0)?;
        if read_result == 0 {
            return Ok(0);
        }
        
        let copy_len = bytes_to_read.min(cluster_size - offset_in_cluster);
        buffer[0..copy_len].copy_from_slice(&temp_buffer[offset_in_cluster..offset_in_cluster + copy_len]);
        
        file.offset += copy_len as u64;
        Ok(copy_len)
    }
    
    fn write(&self, file: &mut File, buffer: &[u8]) -> Result<usize, FsError> {
        if !file.mode.write {
            return Err(FsError::PermissionDenied);
        }
        
        let start_cluster = file.inode as u32;
        let bytes_written = self.write_cluster_chain(start_cluster, buffer)?;
        
        // Update file size if we wrote past current size
        if file.offset + bytes_written as u64 > file.size {
            file.size = file.offset + bytes_written as u64;
        }
        
        file.offset += bytes_written as u64;
        Ok(bytes_written)
    }
    
    fn seek(&self, file: &mut File, offset: i64, whence: SeekWhence) -> Result<u64, FsError> {
        let new_offset = match whence {
            SeekWhence::Start => offset as u64,
            SeekWhence::Current => (file.offset as i64 + offset) as u64,
            SeekWhence::End => (file.size as i64 + offset) as u64,
        };
        
        if new_offset > file.size {
            return Err(FsError::InvalidPath);
        }
        
        file.offset = new_offset;
        Ok(new_offset)
    }
    
    fn stat(&self, path: &str) -> Result<FileStat, FsError> {
        let entry = self.find_file(path)?;
        
        let attr = entry.attr;
        let is_directory = attr & 0x10 != 0;
        let is_read_only = attr & 0x01 != 0;
        let is_hidden = attr & 0x02 != 0;
        let is_system = attr & 0x04 != 0;
        let is_volume = attr & 0x08 != 0;
        
        let cluster_hi = entry.fst_clus_hi as u32;
        let cluster_lo = entry.fst_clus_lo as u32;
        let start_cluster = (cluster_hi << 16) | cluster_lo;
        
        Ok(FileStat {
            inode: start_cluster as u64,
            size: entry.file_size as u64,
            mode: FileMode {
                read: !is_read_only,
                write: !is_read_only && !is_volume,
                execute: false,
            },
            file_type: if is_directory {
                FileType::Directory
            } else {
                FileType::Regular
            },
            created: 0,
            modified: 0,
            accessed: 0,
        })
    }
    
    fn readdir(&self, path: &str) -> Result<Vec<DirEntry>, FsError> {
        let entry = self.find_file(path)?;
        
        let attr = entry.attr;
        if attr & 0x10 == 0 {
            return Err(FsError::NotADirectory);
        }
        
        let cluster_hi = entry.fst_clus_hi as u32;
        let cluster_lo = entry.fst_clus_lo as u32;
        let start_cluster = (cluster_hi << 16) | cluster_lo;
        
        let mut entries = Vec::new();
        let mut current_cluster = start_cluster;
        let mut buffer = [0u8; SECTOR_SIZE];
        
        loop {
            let sector = if current_cluster == 0 && !self.is_fat32 {
                self.root_dir_start
            } else {
                Self::cluster_to_sector(&self.boot_sector, current_cluster)
            };
            
            self.driver.read_sector(sector, &mut buffer)
                .map_err(|_| FsError::IoError)?;
            
            for i in 0..16 {
                let offset = i * 32;
                if buffer[offset] == 0 {
                    break;
                }
                
                if buffer[offset] == 0xE5 {
                    continue;
                }
                
                let entry = unsafe {
                    let mut entry = FatDirEntry {
                        name: [0; 11],
                        attr: 0,
                        nt_res: 0,
                        crt_time_tenth: 0,
                        crt_time: 0,
                        crt_date: 0,
                        lst_acc_date: 0,
                        fst_clus_hi: 0,
                        wrt_time: 0,
                        wrt_date: 0,
                        fst_clus_lo: 0,
                        file_size: 0,
                    };
                    
                    core::ptr::copy_nonoverlapping(
                        buffer[offset..].as_ptr(),
                        &mut entry as *mut _ as *mut u8,
                        core::mem::size_of::<FatDirEntry>(),
                    );
                    
                    entry
                };
                
                let name = Self::format_name(&entry.name);
                let attr = entry.attr;
                
                let file_type = if attr & 0x10 != 0 {
                    FileType::Directory
                } else {
                    FileType::Regular
                };
                
                let cluster_hi = entry.fst_clus_hi as u32;
                let cluster_lo = entry.fst_clus_lo as u32;
                let inode = ((cluster_hi << 16) | cluster_lo) as u64;
                
                entries.push(DirEntry {
                    name,
                    inode,
                    file_type,
                });
            }
            
            if current_cluster == 0 && !self.is_fat32 {
                break;
            }
            
            let next_cluster = self.read_fat_entry(current_cluster)?;
            if next_cluster >= 0x0FFFFFF8 {
                break;
            }
            
            current_cluster = next_cluster;
        }
        
        Ok(entries)
    }
    
    fn mkdir(&self, path: &str) -> Result<(), FsError> {
        // In a real implementation, we would:
        // 1. Find parent directory
        // 2. Allocate cluster for new directory
        // 3. Create "." and ".." entries
        // 4. Add directory entry to parent
        
        info!("FAT mkdir: {}", path);
        Ok(())
    }
    
    fn rmdir(&self, path: &str) -> Result<(), FsError> {
        // In a real implementation, we would:
        // 1. Check if directory is empty
        // 2. Free clusters in FAT
        // 3. Remove directory entry
        
        info!("FAT rmdir: {}", path);
        Ok(())
    }
    
    fn unlink(&self, path: &str) -> Result<(), FsError> {
        // In a real implementation, we would:
        // 1. Find file entry
        // 2. Free clusters in FAT
        // 3. Mark directory entry as deleted
        
        info!("FAT unlink: {}", path);
        Ok(())
    }
    
    fn truncate(&self, path: &str, size: u64) -> Result<(), FsError> {
        // In a real implementation, we would:
        // 1. Find file entry
        // 2. Adjust cluster chain length
        // 3. Update file size in directory entry
        
        info!("FAT truncate: {} to {} bytes", path, size);
        Ok(())
    }
}