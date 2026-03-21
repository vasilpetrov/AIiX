use x86_64_port::access::{User, Group, UserDatabase};

fn main() {
    println!("Testing UserDatabase management:");
    
    // Create a database with defaults
    let db = UserDatabase::with_defaults();
    
    println!("  Database statistics:");
    println!("    User count: {} (should be at least 2)", db.user_count());
    println!("    Group count: {} (should be at least 2)", db.group_count());
    
    // Test user lookups
    println!("\n  User lookups:");
    if let Some(root_user) = db.get_user_by_uid(0) {
        println!("    ✓ Found root user by UID 0: {}", root_user.name);
    } else {
        println!("    ✗ Could not find root user by UID 0");
    }
    
    if let Some(root_user) = db.get_user_by_name("root") {
        println!("    ✓ Found root user by name 'root': UID {}", root_user.uid);
    } else {
        println!("    ✗ Could not find root user by name 'root'");
    }
    
    if let Some(nobody_user) = db.get_user_by_uid(65534) {
        println!("    ✓ Found nobody user by UID 65534: {}", nobody_user.name);
    } else {
        println!("    ✗ Could not find nobody user by UID 65534");
    }
    
    // Test group lookups
    println!("\n  Group lookups:");
    if let Some(root_group) = db.get_group_by_gid(0) {
        println!("    ✓ Found root group by GID 0: {}", root_group.name);
    } else {
        println!("    ✗ Could not find root group by GID 0");
    }
    
    if let Some(root_group) = db.get_group_by_name("root") {
        println!("    ✓ Found root group by name 'root': GID {}", root_group.gid);
    } else {
        println!("    ✗ Could not find root group by name 'root'");
    }
    
    // Test authentication
    println!("\n  Authentication:");
    println!("    Authenticating root with empty password: {:?}", db.authenticate("root", ""));
    println!("    Authenticating nonexistent user: {:?}", db.authenticate("nonexistent", ""));
    
    // Test UID/GID finding
    println!("\n  Next available IDs:");
    println!("    Next available UID: {} (should be > 65534)", db.find_next_uid());
    println!("    Next available GID: {} (should be > 100)", db.find_next_gid());
    
    // Test all users/groups listing
    println!("\n  All users:");
    for uid in db.get_all_uids() {
        if let Some(user) = db.get_user_by_uid(uid) {
            println!("    UID {}: {}", uid, user.name);
        }
    }
    
    println!("\n  All groups:");
    for gid in db.get_all_gids() {
        if let Some(group) = db.get_group_by_gid(gid) {
            println!("    GID {}: {}", gid, group.name);
        }
    }
}
