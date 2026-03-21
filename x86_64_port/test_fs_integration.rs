use x86_64_port::fs::FS;
use x86_64_port::access::{ROOT_UID, ROOT_GID};

fn main() {
    println!("Testing filesystem integration:");
    
    let fs = FS.lock();
    
    // Check if user database files exist
    println!("  Checking user database files:");
    
    if let Some(passwd) = fs.read_file("/etc/passwd") {
        println!("    ✓ /etc/passwd exists");
        println!("      Size: {} bytes", passwd.data.len());
        println!("      Mode: {:06o}", passwd.mode);
        println!("      UID: {} (should be {})", passwd.uid, ROOT_UID);
        println!("      GID: {} (should be {})", passwd.gid, ROOT_GID);
        
        // Show first few lines
        let content = String::from_utf8_lossy(&passwd.data);
        let lines: Vec<&str> = content.lines().collect();
        println!("      First {} lines:", lines.len().min(3));
        for i in 0..lines.len().min(3) {
            println!("        {}", lines[i]);
        }
    } else {
        println!("    ✗ /etc/passwd does not exist");
    }
    
    if let Some(group) = fs.read_file("/etc/group") {
        println!("    ✓ /etc/group exists");
        println!("      Size: {} bytes", group.data.len());
        println!("      Mode: {:06o}", group.mode);
        println!("      UID: {} (should be {})", group.uid, ROOT_UID);
        println!("      GID: {} (should be {})", group.gid, ROOT_GID);
        
        // Show first few lines
        let content = String::from_utf8_lossy(&group.data);
        let lines: Vec<&str> = content.lines().collect();
        println!("      First {} lines:", lines.len().min(3));
        for i in 0..lines.len().min(3) {
            println!("        {}", lines[i]);
        }
    } else {
        println!("    ✗ /etc/group does not exist");
    }
    
    if let Some(shadow) = fs.read_file("/etc/shadow") {
        println!("    ✓ /etc/shadow exists");
        println!("      Size: {} bytes", shadow.data.len());
        println!("      Mode: {:06o} (should be 0600)", shadow.mode);
        println!("      UID: {} (should be {})", shadow.uid, ROOT_UID);
        println!("      GID: {} (should be {})", shadow.gid, ROOT_GID);
    } else {
        println!("    ✗ /etc/shadow does not exist");
    }
    
    // Check directory permissions
    println!("\n  Checking directory permissions:");
    
    if let Some(etc_dir) = fs.read_file("/etc") {
        println!("    /etc directory:");
        println!("      Mode: {:06o}", etc_dir.mode);
        println!("      UID: {} (should be {})", etc_dir.uid, ROOT_UID);
        println!("      GID: {} (should be {})", etc_dir.gid, ROOT_GID);
        println!("      Is directory: {}", (etc_dir.mode & 0o170000) == 0o040000);
    }
}
