use x86_64_port::fs::FS;
use x86_64_port::access::{ROOT_UID, ROOT_GID, DEFAULT_FILE_MODE, DEFAULT_DIR_MODE, S_IFREG, S_IFDIR};

fn main() {
    let fs = FS.lock();
    
    // Check root directory
    if let Some(root) = fs.read_file("/") {
        println!("Root directory:");
        println!("  Mode: {:06o} (should be {:06o} with dir bit)", root.mode, S_IFDIR | DEFAULT_DIR_MODE);
        println!("  UID: {} (should be {})", root.uid, ROOT_UID);
        println!("  GID: {} (should be {})", root.gid, ROOT_GID);
        println!("  Size: {} bytes", root.size);
        
        // Verify it's a directory
        if (root.mode & S_IFDIR) != 0 {
            println!("  ✓ Is a directory");
        } else {
            println!("  ✗ NOT a directory (bug!)");
        }
    }
    
    // Check a regular file
    if let Some(readme) = fs.read_file("/README.md") {
        println!("\nREADME.md file:");
        println!("  Mode: {:06o} (should be {:06o} with file bit)", readme.mode, S_IFREG | DEFAULT_FILE_MODE);
        println!("  UID: {} (should be {})", readme.uid, ROOT_UID);
        println!("  GID: {} (should be {})", readme.gid, ROOT_GID);
        println!("  Size: {} bytes", readme.size);
        
        // Verify it's a regular file
        if (readme.mode & S_IFREG) != 0 {
            println!("  ✓ Is a regular file");
        } else {
            println!("  ✗ NOT a regular file (bug!)");
        }
    }
    
    // Test permission methods
    println!("\nTesting filesystem permission methods:");
    
    if let Some(mode) = fs.get_file_mode("/etc/hostname") {
        println!("  /etc/hostname mode: {:06o}", mode);
    }
    
    if let Some((uid, gid)) = fs.get_file_owner("/etc/hostname") {
        println!("  /etc/hostname owner: UID={}, GID={}", uid, gid);
    }
    
    if let Some(size) = fs.get_file_size("/etc/hostname") {
        println!("  /etc/hostname size: {} bytes", size);
    }
}
