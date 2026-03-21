use crate::{debug, error, info, warn};

pub fn run_basic_tests() {
    info!("Running basic tests...");
    
    // Test memory allocation
    if crate::mm::test_allocation() {
        info!("✓ Memory allocation test passed");
    } else {
        error!("✗ Memory allocation test failed");
    }
    
    // Test logging at different levels
    debug!("This is a debug message");
    info!("This is an info message");
    warn!("This is a warning message");
    
    info!("Basic tests completed");
}