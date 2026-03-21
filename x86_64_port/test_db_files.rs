use x86_64_port::fs::FS;

fn main() {
    let fs = FS.lock();
    
    println!("Checking user database files in filesystem:");
    
    // Check /etc/passwd
    if let Some(passwd) = fs.read_file("/etc/passwd") {
        println!("\n/etc/passwd content:");
        let content = String::from_utf8_lossy(&passwd.data);
        println!("{}", content);
        
        // Count lines
        let lines: Vec<&str> = content.lines().collect();
        println!("\nTotal users: {}", lines.len());
    }
    
    // Check /etc/group
    if let Some(group) = fs.read_file("/etc/group") {
        println!("\n/etc/group content:");
        let content = String::from_utf8_lossy(&group.data);
        println!("{}", content);
        
        // Count lines
        let lines: Vec<&str> = content.lines().collect();
        println!("\nTotal groups: {}", lines.len());
    }
    
    // Check /etc/shadow
    if let Some(shadow) = fs.read_file("/etc/shadow") {
        println!("\n/etc/shadow size: {} bytes", shadow.data.len());
        println!("Mode: {:06o}", shadow.mode);
    }
}
