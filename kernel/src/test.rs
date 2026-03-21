use crate::syscall;

pub fn test_syscalls() {
    info!("=== System Call Tests ===");
    
    test_sys_write();
    test_sys_read();
    test_sys_open_close();
    test_sys_mmap();
    test_sys_socket();
    
    info!("All system call tests passed!");
}

fn test_sys_write() {
    info!("Testing sys_write...");
    
    let test_string = b"Hello from sys_write test!\n";
    let result = syscall::sys_write(1, test_string.as_ptr(), test_string.len());
    
    assert!(result == test_string.len() as isize, "sys_write failed");
    info!("sys_write test passed");
}

fn test_sys_read() {
    info!("Testing sys_read...");
    
    let mut buffer = [0u8; 16];
    let result = syscall::sys_read(0, buffer.as_mut_ptr(), buffer.len());
    
    assert!(result >= 0, "sys_read failed");
    info!("sys_read test passed (read {} bytes)", result);
}

fn test_sys_open_close() {
    info!("Testing sys_open and sys_close...");
    
    let test_path = b"/test.txt\0";
    let fd = syscall::sys_open(test_path.as_ptr(), 0o200, 0);
    
    if fd >= 0 {
        info!("sys_open test passed (fd = {})", fd);
        
        let close_result = syscall::sys_close(fd as i32);
        assert!(close_result == 0, "sys_close failed");
        info!("sys_close test passed");
    } else {
        info!("sys_open failed (expected for non-existent file)");
    }
}

fn test_sys_mmap() {
    info!("Testing sys_mmap and sys_munmap...");
    
    let ptr = syscall::sys_mmap(
        core::ptr::null_mut(),
        4096,
        0x3,
        0x22,
        -1,
        0,
    );
    
    assert!(!ptr.is_null(), "sys_mmap failed");
    info!("sys_mmap test passed (allocated at 0x{:x})", ptr as usize);
    
    let munmap_result = syscall::sys_munmap(ptr, 4096);
    assert!(munmap_result == 0, "sys_munmap failed");
    info!("sys_munmap test passed");
}

fn test_sys_socket() {
    info!("Testing sys_socket...");
    
    let fd = syscall::sys_socket(2, 1, 0);
    
    if fd >= 0 {
        info!("sys_socket test passed (fd = {})", fd);
        
        let close_result = syscall::sys_close(fd as i32);
        assert!(close_result == 0, "sys_close failed for socket");
    } else {
        info!("sys_socket failed (expected without network driver)");
    }
}

#[macro_export]
macro_rules! assert {
    ($cond:expr, $msg:expr) => {
        if !$cond {
            error!("Assertion failed: {}", $msg);
            panic!($msg);
        }
    };
}