use x86_64_port::access::ProcessContext;

fn main() {
    println!("Testing Process Context:");
    
    // Test root context
    let root_ctx = ProcessContext::new_root();
    println!("  Root context:");
    println!("    UID: {} (should be 0)", root_ctx.uid);
    println!("    EUID: {} (should be 0)", root_ctx.euid);
    println!("    Is root: {} (should be true)", root_ctx.is_root());
    println!("    Umask: {} (should be 0022)", root_ctx.umask_string());
    
    // Test user context
    let user_ctx = ProcessContext::new_user(1000, 1000);
    println!("  User context (UID 1000):");
    println!("    UID: {} (should be 1000)", user_ctx.uid);
    println!("    EUID: {} (should be 1000)", user_ctx.euid);
    println!("    Is root: {} (should be false)", user_ctx.is_root());
    println!("    In group 1000: {} (should be true)", user_ctx.in_group(1000));
    println!("    In group 2000: {} (should be false)", user_ctx.in_group(2000));
    
    // Test permission checking
    println!("  Permission checking:");
    println!("    Root can access file 0644 (read): {}", root_ctx.can_access_file(1000, 1000, 0o644, false));
    println!("    Root can access file 0644 (write): {}", root_ctx.can_access_file(1000, 1000, 0o644, true));
    println!("    User can access own file 0600 (read): {}", user_ctx.can_access_file(1000, 1000, 0o600, false));
    println!("    User can access own file 0600 (write): {}", user_ctx.can_access_file(1000, 1000, 0o600, true));
    println!("    User cannot access other's file 0600 (read): {}", user_ctx.can_access_file(2000, 2000, 0o600, false));
}
