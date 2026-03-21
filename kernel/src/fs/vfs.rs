use spin::Mutex;
use crate::fs::{FileSystem, FileSystemOps, File, FileMode, FsError, FileStat, DirEntry, SeekWhence};

pub struct VirtualFileSystem {
    root: Option<&'static dyn FileSystemOps>,
    mounts: Vec<Mount>,
}

struct Mount {
    path: String,
    filesystem: &'static dyn FileSystemOps,
}

impl VirtualFileSystem {
    pub const fn new() -> Self {
        Self {
            root: None,
            mounts: Vec::new(),
        }
    }
    
    pub fn mount(&mut self, path: &str, fs: &'static dyn FileSystemOps) -> Result<(), FsError> {
        if path == "/" {
            self.root = Some(fs);
            fs.mount()?;
            info!("Root filesystem mounted");
        } else {
            self.mounts.push(Mount {
                path: path.to_string(),
                filesystem: fs,
            });
            fs.mount()?;
            info!("Filesystem mounted at '{}'", path);
        }
        
        Ok(())
    }
    
    pub fn unmount(&mut self, path: &str) -> Result<(), FsError> {
        if path == "/" {
            if let Some(fs) = self.root {
                fs.unmount()?;
                self.root = None;
                info!("Root filesystem unmounted");
            }
        } else {
            let index = self.mounts.iter()
                .position(|m| m.path == path)
                .ok_or(FsError::NotFound)?;
            
            let mount = self.mounts.remove(index);
            mount.filesystem.unmount()?;
            info!("Filesystem unmounted from '{}'", path);
        }
        
        Ok(())
    }
    
    fn resolve(&self, path: &str) -> Result<(&'static dyn FileSystemOps, &str), FsError> {
        if path == "/" {
            self.root.ok_or(FsError::NotFound).map(|fs| (fs, ""))
        } else {
            let mut best_match: Option<(&Mount, &str)> = None;
            
            for mount in &self.mounts {
                if path.starts_with(&mount.path) {
                    let remaining = &path[mount.path.len()..];
                    let remaining = if remaining.starts_with('/') { &remaining[1..] } else { remaining };
                    
                    if let Some((current_mount, current_remaining)) = best_match {
                        if mount.path.len() > current_mount.path.len() {
                            best_match = Some((mount, remaining));
                        }
                    } else {
                        best_match = Some((mount, remaining));
                    }
                }
            }
            
            if let Some((mount, remaining)) = best_match {
                Ok((mount.filesystem, remaining))
            } else {
                self.root.ok_or(FsError::NotFound).map(|fs| (fs, path))
            }
        }
    }
    
    pub fn open(&self, path: &str, mode: FileMode) -> Result<File, FsError> {
        let (fs, remaining) = self.resolve(path)?;
        fs.open(remaining, mode)
    }
    
    pub fn close(&self, file: &File) -> Result<(), FsError> {
        let (fs, _) = self.resolve("/")?;
        fs.close(file)
    }
    
    pub fn read(&self, file: &mut File, buffer: &mut [u8]) -> Result<usize, FsError> {
        let (fs, _) = self.resolve("/")?;
        fs.read(file, buffer)
    }
    
    pub fn write(&self, file: &mut File, buffer: &[u8]) -> Result<usize, FsError> {
        let (fs, _) = self.resolve("/")?;
        fs.write(file, buffer)
    }
    
    pub fn seek(&self, file: &mut File, offset: i64, whence: SeekWhence) -> Result<u64, FsError> {
        let (fs, _) = self.resolve("/")?;
        fs.seek(file, offset, whence)
    }
    
    pub fn stat(&self, path: &str) -> Result<FileStat, FsError> {
        let (fs, remaining) = self.resolve(path)?;
        fs.stat(remaining)
    }
    
    pub fn readdir(&self, path: &str) -> Result<Vec<DirEntry>, FsError> {
        let (fs, remaining) = self.resolve(path)?;
        fs.readdir(remaining)
    }
    
    pub fn mkdir(&self, path: &str) -> Result<(), FsError> {
        let (fs, remaining) = self.resolve(path)?;
        fs.mkdir(remaining)
    }
    
    pub fn rmdir(&self, path: &str) -> Result<(), FsError> {
        let (fs, remaining) = self.resolve(path)?;
        fs.rmdir(remaining)
    }
    
    pub fn unlink(&self, path: &str) -> Result<(), FsError> {
        let (fs, remaining) = self.resolve(path)?;
        fs.unlink(remaining)
    }
    
    pub fn truncate(&self, path: &str, size: u64) -> Result<(), FsError> {
        let (fs, remaining) = self.resolve(path)?;
        fs.truncate(remaining, size)
    }
}

static VFS: Mutex<VirtualFileSystem> = Mutex::new(VirtualFileSystem::new());

pub fn init() {
    info!("Virtual File System initialized");
}

pub fn mount(path: &str, fs: &'static dyn FileSystemOps) -> Result<(), FsError> {
    VFS.lock().mount(path, fs)
}

pub fn unmount(path: &str) -> Result<(), FsError> {
    VFS.lock().unmount(path)
}

pub fn open(path: &str, mode: FileMode) -> Result<File, FsError> {
    VFS.lock().open(path, mode)
}

pub fn close(file: &File) -> Result<(), FsError> {
    VFS.lock().close(file)
}

pub fn read(file: &mut File, buffer: &mut [u8]) -> Result<usize, FsError> {
    VFS.lock().read(file, buffer)
}

pub fn write(file: &mut File, buffer: &[u8]) -> Result<usize, FsError> {
    VFS.lock().write(file, buffer)
}

pub fn seek(file: &mut File, offset: i64, whence: SeekWhence) -> Result<u64, FsError> {
    VFS.lock().seek(file, offset, whence)
}

pub fn stat(path: &str) -> Result<FileStat, FsError> {
    VFS.lock().stat(path)
}

pub fn readdir(path: &str) -> Result<Vec<DirEntry>, FsError> {
    VFS.lock().readdir(path)
}

pub fn mkdir(path: &str) -> Result<(), FsError> {
    VFS.lock().mkdir(path)
}

pub fn rmdir(path: &str) -> Result<(), FsError> {
    VFS.lock().rmdir(path)
}

pub fn unlink(path: &str) -> Result<(), FsError> {
    VFS.lock().unlink(path)
}

pub fn truncate(path: &str, size: u64) -> Result<(), FsError> {
    VFS.lock().truncate(path, size)
}