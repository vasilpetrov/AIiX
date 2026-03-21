use spin::Mutex;
use crate::mm::{PhysicalAddress, VirtualAddress};
use crate::driver::{Driver, DeviceType, DriverError};

pub mod vfs;
pub mod ramfs;
pub mod fat;

static FS_MANAGER: Mutex<FsManager> = Mutex::new(FsManager::new());

pub struct FileSystem {
    pub name: &'static str,
    pub driver: Option<Driver>,
    pub mount_point: &'static str,
    pub capabilities: FsCapabilities,
}

pub struct FsCapabilities {
    pub can_read: bool,
    pub can_write: bool,
    pub can_create: bool,
    pub can_delete: bool,
    pub can_truncate: bool,
    pub can_seek: bool,
}

#[derive(Debug)]
pub enum FsError {
    NotFound,
    PermissionDenied,
    InvalidPath,
    IoError,
    NoSpace,
    AlreadyExists,
    NotEmpty,
    NotADirectory,
    NotAFile,
    Busy,
    DriverError(DriverError),
}

impl From<DriverError> for FsError {
    fn from(err: DriverError) -> Self {
        FsError::DriverError(err)
    }
}

pub struct File {
    pub inode: u64,
    pub size: u64,
    pub offset: u64,
    pub mode: FileMode,
}

#[derive(Debug, Clone, Copy)]
pub struct FileMode {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

pub struct Directory {
    pub inode: u64,
    pub entries: Vec<DirEntry>,
}

pub struct DirEntry {
    pub name: String,
    pub inode: u64,
    pub file_type: FileType,
}

#[derive(Debug, Clone, Copy)]
pub enum FileType {
    Regular,
    Directory,
    Symlink,
    CharDevice,
    BlockDevice,
    Fifo,
    Socket,
}

pub trait FileSystemOps {
    fn mount(&mut self) -> Result<(), FsError>;
    fn unmount(&mut self) -> Result<(), FsError>;
    fn open(&self, path: &str, mode: FileMode) -> Result<File, FsError>;
    fn close(&self, file: &File) -> Result<(), FsError>;
    fn read(&self, file: &mut File, buffer: &mut [u8]) -> Result<usize, FsError>;
    fn write(&self, file: &mut File, buffer: &[u8]) -> Result<usize, FsError>;
    fn seek(&self, file: &mut File, offset: i64, whence: SeekWhence) -> Result<u64, FsError>;
    fn stat(&self, path: &str) -> Result<FileStat, FsError>;
    fn readdir(&self, path: &str) -> Result<Vec<DirEntry>, FsError>;
    fn mkdir(&self, path: &str) -> Result<(), FsError>;
    fn rmdir(&self, path: &str) -> Result<(), FsError>;
    fn unlink(&self, path: &str) -> Result<(), FsError>;
    fn truncate(&self, path: &str, size: u64) -> Result<(), FsError>;
}

pub struct FileStat {
    pub inode: u64,
    pub size: u64,
    pub mode: FileMode,
    pub file_type: FileType,
    pub created: u64,
    pub modified: u64,
    pub accessed: u64,
}

#[derive(Debug, Clone, Copy)]
pub enum SeekWhence {
    Start,
    Current,
    End,
}

struct FsManager {
    filesystems: [Option<FileSystem>; 8],
    mounts: [Option<Mount>; 16],
}

struct Mount {
    filesystem: &'static str,
    mount_point: &'static str,
    options: MountOptions,
}

struct MountOptions {
    read_only: bool,
    no_exec: bool,
    no_suid: bool,
}

impl FsManager {
    const fn new() -> Self {
        Self {
            filesystems: [const { None }; 8],
            mounts: [const { None }; 16],
        }
    }
    
    fn register_filesystem(&mut self, fs: FileSystem) -> Result<(), FsError> {
        for slot in &mut self.filesystems {
            if slot.is_none() {
                *slot = Some(fs);
                return Ok(());
            }
        }
        
        Err(FsError::Busy)
    }
    
    fn mount(&mut self, fs_name: &str, mount_point: &str) -> Result<(), FsError> {
        let fs = self.filesystems.iter()
            .find(|f| f.as_ref().map(|fs| fs.name == fs_name).unwrap_or(false))
            .and_then(|f| f.as_ref())
            .ok_or(FsError::NotFound)?;
        
        for slot in &mut self.mounts {
            if slot.is_none() {
                *slot = Some(Mount {
                    filesystem: fs.name,
                    mount_point,
                    options: MountOptions {
                        read_only: false,
                        no_exec: false,
                        no_suid: false,
                    },
                });
                
                info!("Filesystem '{}' mounted at '{}'", fs_name, mount_point);
                return Ok(());
            }
        }
        
        Err(FsError::Busy)
    }
    
    fn resolve_path(&self, path: &str) -> Result<(&FileSystem, &str), FsError> {
        let mut best_match: Option<(&Mount, &str)> = None;
        
        for mount in &self.mounts {
            if let Some(ref m) = mount {
                if path.starts_with(m.mount_point) {
                    let remaining = &path[m.mount_point.len()..];
                    let remaining = if remaining.starts_with('/') { &remaining[1..] } else { remaining };
                    
                    if let Some((_, current_remaining)) = best_match {
                        if m.mount_point.len() > current_remaining.len() {
                            best_match = Some((m, remaining));
                        }
                    } else {
                        best_match = Some((m, remaining));
                    }
                }
            }
        }
        
        if let Some((mount, remaining)) = best_match {
            let fs = self.filesystems.iter()
                .find(|f| f.as_ref().map(|fs| fs.name == mount.filesystem).unwrap_or(false))
                .and_then(|f| f.as_ref())
                .ok_or(FsError::NotFound)?;
            
            Ok((fs, remaining))
        } else {
            Err(FsError::NotFound)
        }
    }
}

pub fn init() {
    info!("Filesystem layer initialized");
    
    let mut manager = FS_MANAGER.lock();
    
    let ramfs = FileSystem {
        name: "ramfs",
        driver: None,
        mount_point: "/",
        capabilities: FsCapabilities {
            can_read: true,
            can_write: true,
            can_create: true,
            can_delete: true,
            can_truncate: true,
            can_seek: true,
        },
    };
    
    if manager.register_filesystem(ramfs).is_ok() {
        info!("RAM filesystem registered");
    }
    
    if manager.mount("ramfs", "/").is_ok() {
        info!("RAM filesystem mounted at /");
    }
}

pub fn mount(fs_name: &str, mount_point: &str) -> Result<(), FsError> {
    FS_MANAGER.lock().mount(fs_name, mount_point)
}

pub fn open(path: &str, mode: FileMode) -> Result<File, FsError> {
    let manager = FS_MANAGER.lock();
    let (fs, remaining) = manager.resolve_path(path)?;
    
    if let Some(ref driver) = fs.driver {
        let response = driver.send_command(crate::driver::DriverCommand::Read)?;
        if response.status != 0 {
            return Err(FsError::DriverError(DriverError::IoError));
        }
    }
    
    Ok(File {
        inode: 0,
        size: 0,
        offset: 0,
        mode,
    })
}

pub fn read(file: &mut File, buffer: &mut [u8]) -> Result<usize, FsError> {
    if !file.mode.read {
        return Err(FsError::PermissionDenied);
    }
    
    let bytes_to_read = buffer.len().min((file.size - file.offset) as usize);
    
    for i in 0..bytes_to_read {
        buffer[i] = 0;
    }
    
    file.offset += bytes_to_read as u64;
    Ok(bytes_to_read)
}

pub fn write(file: &mut File, buffer: &[u8]) -> Result<usize, FsError> {
    if !file.mode.write {
        return Err(FsError::PermissionDenied);
    }
    
    file.size = file.size.max(file.offset + buffer.len() as u64);
    file.offset += buffer.len() as u64;
    
    Ok(buffer.len())
}

pub fn seek(file: &mut File, offset: i64, whence: SeekWhence) -> Result<u64, FsError> {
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