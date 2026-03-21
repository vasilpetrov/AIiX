use spin::Mutex;
use crate::fs::{FileSystemOps, File, FileMode, FsError, FileStat, DirEntry, SeekWhence, FileType};

struct RamFsNode {
    name: String,
    inode: u64,
    data: Vec<u8>,
    mode: FileMode,
    file_type: FileType,
    children: Vec<RamFsNode>,
    created: u64,
    modified: u64,
    accessed: u64,
}

impl RamFsNode {
    fn new(name: String, inode: u64, file_type: FileType) -> Self {
        let now = 0;
        
        Self {
            name,
            inode,
            data: Vec::new(),
            mode: FileMode {
                read: true,
                write: true,
                execute: file_type == FileType::Directory,
            },
            file_type,
            children: Vec::new(),
            created: now,
            modified: now,
            accessed: now,
        }
    }
    
    fn find_child(&mut self, name: &str) -> Option<&mut RamFsNode> {
        self.children.iter_mut().find(|child| child.name == name)
    }
    
    fn add_child(&mut self, child: RamFsNode) -> Result<(), FsError> {
        if self.file_type != FileType::Directory {
            return Err(FsError::NotADirectory);
        }
        
        if self.find_child(&child.name).is_some() {
            return Err(FsError::AlreadyExists);
        }
        
        self.children.push(child);
        self.modified = 0;
        Ok(())
    }
    
    fn remove_child(&mut self, name: &str) -> Result<(), FsError> {
        if self.file_type != FileType::Directory {
            return Err(FsError::NotADirectory);
        }
        
        let index = self.children.iter()
            .position(|child| child.name == name)
            .ok_or(FsError::NotFound)?;
        
        let child = &self.children[index];
        if child.file_type == FileType::Directory && !child.children.is_empty() {
            return Err(FsError::NotEmpty);
        }
        
        self.children.remove(index);
        self.modified = 0;
        Ok(())
    }
}

pub struct RamFs {
    root: RamFsNode,
    next_inode: u64,
    mounted: bool,
}

impl RamFs {
    pub const fn new() -> Self {
        Self {
            root: RamFsNode::new("".to_string(), 1, FileType::Directory),
            next_inode: 2,
            mounted: false,
        }
    }
    
    fn allocate_inode(&mut self) -> u64 {
        let inode = self.next_inode;
        self.next_inode += 1;
        inode
    }
    
    fn resolve_path(&mut self, path: &str) -> Result<&mut RamFsNode, FsError> {
        if path.is_empty() || path == "/" {
            return Ok(&mut self.root);
        }
        
        let components: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let mut current = &mut self.root;
        
        for component in components {
            current = current.find_child(component).ok_or(FsError::NotFound)?;
        }
        
        Ok(current)
    }
    
    fn resolve_parent(&mut self, path: &str) -> Result<(&mut RamFsNode, &str), FsError> {
        if path.is_empty() || path == "/" {
            return Err(FsError::InvalidPath);
        }
        
        let components: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        
        if components.is_empty() {
            return Err(FsError::InvalidPath);
        }
        
        let parent_path = &components[..components.len() - 1];
        let name = components[components.len() - 1];
        
        let mut current = &mut self.root;
        
        for component in parent_path {
            current = current.find_child(component).ok_or(FsError::NotFound)?;
        }
        
        Ok((current, name))
    }
}

impl FileSystemOps for RamFs {
    fn mount(&mut self) -> Result<(), FsError> {
        if self.mounted {
            return Err(FsError::Busy);
        }
        
        self.mounted = true;
        
        let etc = RamFsNode::new("etc".to_string(), self.allocate_inode(), FileType::Directory);
        let var = RamFsNode::new("var".to_string(), self.allocate_inode(), FileType::Directory);
        let tmp = RamFsNode::new("tmp".to_string(), self.allocate_inode(), FileType::Directory);
        
        self.root.add_child(etc)?;
        self.root.add_child(var)?;
        self.root.add_child(tmp)?;
        
        info!("RAM filesystem mounted");
        Ok(())
    }
    
    fn unmount(&mut self) -> Result<(), FsError> {
        if !self.mounted {
            return Err(FsError::NotFound);
        }
        
        self.mounted = false;
        info!("RAM filesystem unmounted");
        Ok(())
    }
    
    fn open(&self, path: &str, mode: FileMode) -> Result<File, FsError> {
        let mut current = &self.root;
        
        if !path.is_empty() && path != "/" {
            let components: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
            
            for component in components {
                current = current.children.iter()
                    .find(|child| child.name == component)
                    .ok_or(FsError::NotFound)?;
            }
        }
        
        if current.file_type == FileType::Directory && mode.write {
            return Err(FsError::PermissionDenied);
        }
        
        Ok(File {
            inode: current.inode,
            size: current.data.len() as u64,
            offset: 0,
            mode,
        })
    }
    
    fn close(&self, _file: &File) -> Result<(), FsError> {
        Ok(())
    }
    
    fn read(&self, file: &mut File, buffer: &mut [u8]) -> Result<usize, FsError> {
        let node = self.resolve_path("")?;
        
        if node.file_type != FileType::Regular {
            return Err(FsError::NotAFile);
        }
        
        if !file.mode.read {
            return Err(FsError::PermissionDenied);
        }
        
        let bytes_to_read = buffer.len().min((node.data.len() as u64 - file.offset) as usize);
        
        if bytes_to_read > 0 {
            let start = file.offset as usize;
            let end = start + bytes_to_read;
            buffer[..bytes_to_read].copy_from_slice(&node.data[start..end]);
        }
        
        file.offset += bytes_to_read as u64;
        Ok(bytes_to_read)
    }
    
    fn write(&self, file: &mut File, buffer: &[u8]) -> Result<usize, FsError> {
        let node = self.resolve_path("")?;
        
        if node.file_type != FileType::Regular {
            return Err(FsError::NotAFile);
        }
        
        if !file.mode.write {
            return Err(FsError::PermissionDenied);
        }
        
        let start = file.offset as usize;
        let end = start + buffer.len();
        
        if end > node.data.len() {
            return Err(FsError::NoSpace);
        }
        
        node.data[start..end].copy_from_slice(buffer);
        file.offset += buffer.len() as u64;
        
        if file.offset > file.size {
            file.size = file.offset;
        }
        
        Ok(buffer.len())
    }
    
    fn seek(&self, file: &mut File, offset: i64, whence: SeekWhence) -> Result<u64, FsError> {
        let node = self.resolve_path("")?;
        
        let new_offset = match whence {
            SeekWhence::Start => offset as u64,
            SeekWhence::Current => (file.offset as i64 + offset) as u64,
            SeekWhence::End => (node.data.len() as i64 + offset) as u64,
        };
        
        if new_offset > node.data.len() as u64 {
            return Err(FsError::InvalidPath);
        }
        
        file.offset = new_offset;
        Ok(new_offset)
    }
    
    fn stat(&self, path: &str) -> Result<FileStat, FsError> {
        let node = self.resolve_path(path)?;
        
        Ok(FileStat {
            inode: node.inode,
            size: node.data.len() as u64,
            mode: node.mode,
            file_type: node.file_type,
            created: node.created,
            modified: node.modified,
            accessed: node.accessed,
        })
    }
    
    fn readdir(&self, path: &str) -> Result<Vec<DirEntry>, FsError> {
        let node = self.resolve_path(path)?;
        
        if node.file_type != FileType::Directory {
            return Err(FsError::NotADirectory);
        }
        
        let mut entries = Vec::new();
        
        entries.push(DirEntry {
            name: ".".to_string(),
            inode: node.inode,
            file_type: FileType::Directory,
        });
        
        entries.push(DirEntry {
            name: "..".to_string(),
            inode: 1,
            file_type: FileType::Directory,
        });
        
        for child in &node.children {
            entries.push(DirEntry {
                name: child.name.clone(),
                inode: child.inode,
                file_type: child.file_type,
            });
        }
        
        Ok(entries)
    }
    
    fn mkdir(&self, path: &str) -> Result<(), FsError> {
        let (parent, name) = self.resolve_parent(path)?;
        
        if parent.find_child(name).is_some() {
            return Err(FsError::AlreadyExists);
        }
        
        let new_dir = RamFsNode::new(name.to_string(), self.allocate_inode(), FileType::Directory);
        parent.add_child(new_dir)?;
        
        Ok(())
    }
    
    fn rmdir(&self, path: &str) -> Result<(), FsError> {
        let (parent, name) = self.resolve_parent(path)?;
        
        let child = parent.find_child(name).ok_or(FsError::NotFound)?;
        
        if child.file_type != FileType::Directory {
            return Err(FsError::NotADirectory);
        }
        
        if !child.children.is_empty() {
            return Err(FsError::NotEmpty);
        }
        
        parent.remove_child(name)?;
        Ok(())
    }
    
    fn unlink(&self, path: &str) -> Result<(), FsError> {
        let (parent, name) = self.resolve_parent(path)?;
        
        let child = parent.find_child(name).ok_or(FsError::NotFound)?;
        
        if child.file_type == FileType::Directory {
            return Err(FsError::IsDirectory);
        }
        
        parent.remove_child(name)?;
        Ok(())
    }
    
    fn truncate(&self, path: &str, size: u64) -> Result<(), FsError> {
        let node = self.resolve_path(path)?;
        
        if node.file_type != FileType::Regular {
            return Err(FsError::NotAFile);
        }
        
        node.data.resize(size as usize, 0);
        node.modified = 0;
        
        Ok(())
    }
}

static RAMFS: Mutex<RamFs> = Mutex::new(RamFs::new());

pub fn init() {
    info!("RAM filesystem initialized");
}

pub fn get() -> &'static Mutex<RamFs> {
    &RAMFS
}