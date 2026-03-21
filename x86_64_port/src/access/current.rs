//! Current process context management
//!
//! Provides a global way to access the current process context for permission checking.

use crate::access::context::ProcessContext;
use lazy_static::lazy_static;
use spin::Mutex;

lazy_static! {
    /// Global current process context
    /// Starts as root by default
    static ref CURRENT_CONTEXT: Mutex<ProcessContext> = Mutex::new(ProcessContext::new_root());
}

/// Get the current process context
pub fn get_current_context() -> ProcessContext {
    CURRENT_CONTEXT.lock().clone()
}

/// Set the current process context
pub fn set_current_context(context: ProcessContext) {
    *CURRENT_CONTEXT.lock() = context;
}

/// Execute a function with a temporary process context
pub fn with_context<F, R>(context: ProcessContext, f: F) -> R
where
    F: FnOnce() -> R,
{
    let old_context = get_current_context();
    set_current_context(context);
    let result = f();
    set_current_context(old_context);
    result
}

/// Check if current process is root
pub fn current_is_root() -> bool {
    CURRENT_CONTEXT.lock().is_root()
}

/// Get current effective UID
pub fn current_euid() -> u32 {
    CURRENT_CONTEXT.lock().euid
}

/// Get current effective GID
pub fn current_egid() -> u32 {
    CURRENT_CONTEXT.lock().egid
}

/// Set current umask
pub fn set_current_umask(umask: u16) {
    CURRENT_CONTEXT.lock().set_umask(umask);
}

/// Get current umask
pub fn get_current_umask() -> u16 {
    CURRENT_CONTEXT.lock().umask
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::context::ProcessContext;

    #[test]
    fn test_context_management() {
        // Default should be root
        assert!(current_is_root());
        assert_eq!(current_euid(), 0);

        // Change to user context
        let user_context = ProcessContext::new_user(1000, 1000);
        set_current_context(user_context);

        assert!(!current_is_root());
        assert_eq!(current_euid(), 1000);

        // Restore root
        set_current_context(ProcessContext::new_root());
        assert!(current_is_root());
    }

    #[test]
    fn test_with_context() {
        let root_context = ProcessContext::new_root();
        let user_context = ProcessContext::new_user(1000, 1000);

        // Start as root
        assert!(current_is_root());

        // Execute with user context
        let result = with_context(user_context.clone(), || !current_is_root());

        assert!(result);

        // Should be back to root
        assert!(current_is_root());
    }
}
