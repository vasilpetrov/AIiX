use x86_64_port::access::{User, Group};

fn main() {
    println!("Testing User and Group structs:");
    
    // Test root user
    let root_user = User::new_root();
    println!("  Root user:");
    println!("    Name: {} (should be 'root')", root_user.name);
    println!("    UID: {} (should be 0)", root_user.uid);
    println!("    GID: {} (should be 0)", root_user.gid);
    println!("    Home: {} (should be '/root')", root_user.home);
    println!("    Shell: {} (should be '/bin/sh')", root_user.shell);
    println!("    Password: {} (should be 'x')", root_user.password);
    println!("    Groups: {:?} (should contain [0])", root_user.groups);
    
    // Test passwd entry format
    let passwd_entry = root_user.to_passwd_entry();
    println!("    Passwd entry: {}", passwd_entry);
    println!("    Expected: root:x:0:0:root:/root:/bin/sh");
    
    // Test parsing from passwd entry
    match User::from_passwd_entry(&passwd_entry) {
        Ok(parsed_user) => {
            println!("    ✓ Successfully parsed from passwd entry");
            println!("      Parsed name: {}", parsed_user.name);
            println!("      Parsed UID: {}", parsed_user.uid);
        }
        Err(e) => println!("    ✗ Failed to parse: {}", e),
    }
    
    // Test nobody user
    let nobody_user = User::new_nobody();
    println!("\n  Nobody user:");
    println!("    Name: {} (should be 'nobody')", nobody_user.name);
    println!("    UID: {} (should be 65534)", nobody_user.uid);
    println!("    GID: {} (should be 65534)", nobody_user.gid);
    
    // Test root group
    let root_group = Group::new_root();
    println!("\n  Root group:");
    println!("    Name: {} (should be 'root')", root_group.name);
    println!("    GID: {} (should be 0)", root_group.gid);
    println!("    Members: {:?} (should contain ['root'])", root_group.members);
    
    // Test group entry format
    let group_entry = root_group.to_group_entry();
    println!("    Group entry: {}", group_entry);
    println!("    Expected: root:x:0:root");
    
    // Test parsing from group entry
    match Group::from_group_entry(&group_entry) {
        Ok(parsed_group) => {
            println!("    ✓ Successfully parsed from group entry");
            println!("      Parsed name: {}", parsed_group.name);
            println!("      Parsed GID: {}", parsed_group.gid);
        }
        Err(e) => println!("    ✗ Failed to parse: {}", e),
    }
    
    // Test regular group creation
    let users_group = Group::new_group("users".to_string(), 100);
    println!("\n  Users group:");
    println!("    Name: {} (should be 'users')", users_group.name);
    println!("    GID: {} (should be 100)", users_group.gid);
    println!("    Members: {:?} (should be empty)", users_group.members);
}
