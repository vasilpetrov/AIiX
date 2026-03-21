//! Color utilities for shell output
//! Provides ANSI color code support for terminal output

use alloc::format;
use alloc::string::String;
use alloc::string::ToString;

/// ANSI color codes
pub mod ansi {
    pub const RESET: &str = "\x1b[0m";
    pub const BOLD: &str = "\x1b[1m";
    pub const DIM: &str = "\x1b[2m";

    // Regular colors
    pub const BLACK: &str = "\x1b[30m";
    pub const RED: &str = "\x1b[31m";
    pub const GREEN: &str = "\x1b[32m";
    pub const YELLOW: &str = "\x1b[33m";
    pub const BLUE: &str = "\x1b[34m";
    pub const MAGENTA: &str = "\x1b[35m";
    pub const CYAN: &str = "\x1b[36m";
    pub const WHITE: &str = "\x1b[37m";

    // Bright colors
    pub const BRIGHT_BLACK: &str = "\x1b[90m";
    pub const BRIGHT_RED: &str = "\x1b[91m";
    pub const BRIGHT_GREEN: &str = "\x1b[92m";
    pub const BRIGHT_YELLOW: &str = "\x1b[93m";
    pub const BRIGHT_BLUE: &str = "\x1b[94m";
    pub const BRIGHT_MAGENTA: &str = "\x1b[95m";
    pub const BRIGHT_CYAN: &str = "\x1b[96m";
    pub const BRIGHT_WHITE: &str = "\x1b[97m";

    // Background colors
    pub const BG_BLACK: &str = "\x1b[40m";
    pub const BG_RED: &str = "\x1b[41m";
    pub const BG_GREEN: &str = "\x1b[42m";
    pub const BG_YELLOW: &str = "\x1b[43m";
    pub const BG_BLUE: &str = "\x1b[44m";
    pub const BG_MAGENTA: &str = "\x1b[45m";
    pub const BG_CYAN: &str = "\x1b[46m";
    pub const BG_WHITE: &str = "\x1b[47m";
}

/// Color mode for output
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorMode {
    Never,  // Never use colors
    Auto,   // Use colors if terminal supports it
    Always, // Always use colors
}

impl ColorMode {
    /// Create from string
    pub fn from_str(s: &str) -> Self {
        match s {
            "always" => ColorMode::Always,
            "auto" => ColorMode::Auto,
            "never" => ColorMode::Never,
            _ => ColorMode::Never, // Default to never
        }
    }

    /// Check if colors should be used
    pub fn should_use_colors(&self) -> bool {
        match self {
            ColorMode::Always => true,
            ColorMode::Auto => {
                // For now, assume terminal doesn't support colors
                // In a real implementation, check terminfo or $TERM
                false
            }
            ColorMode::Never => false,
        }
    }
}

/// File type colors (LS_COLORS style)
pub struct FileTypeColors {
    pub directory: &'static str,
    pub symlink: &'static str,
    pub socket: &'static str,
    pub pipe: &'static str,
    pub executable: &'static str,
    pub block_device: &'static str,
    pub char_device: &'static str,
    pub setuid: &'static str,
    pub setgid: &'static str,
    pub sticky_writable: &'static str,
    pub other_writable: &'static str,
}

impl Default for FileTypeColors {
    fn default() -> Self {
        Self {
            directory: ansi::BLUE,
            symlink: ansi::CYAN,
            socket: ansi::MAGENTA,
            pipe: ansi::YELLOW,
            executable: ansi::GREEN,
            block_device: ansi::BLUE,
            char_device: ansi::BLUE,
            setuid: ansi::RED,
            setgid: ansi::CYAN,
            sticky_writable: ansi::GREEN,
            other_writable: ansi::YELLOW,
        }
    }
}

/// Colorizer for file listings
pub struct Colorizer {
    mode: ColorMode,
    colors: FileTypeColors,
}

impl Colorizer {
    /// Create a new colorizer
    pub fn new(mode: ColorMode) -> Self {
        Self {
            mode,
            colors: FileTypeColors::default(),
        }
    }

    /// Colorize a filename based on file mode
    pub fn colorize_filename(&self, filename: &str, mode: u16) -> String {
        if !self.mode.should_use_colors() {
            return filename.to_string();
        }

        use crate::access::*;

        let color = if (mode & S_IFDIR) != 0 {
            // Directory
            if (mode & S_IWOTH) != 0 && (mode & S_ISVTX) != 0 {
                // Sticky and world-writable directory
                self.colors.sticky_writable
            } else if (mode & S_IWOTH) != 0 {
                // World-writable directory
                self.colors.other_writable
            } else {
                self.colors.directory
            }
        } else if (mode & S_IFLNK) != 0 {
            // Symbolic link (not implemented in AIiX yet)
            self.colors.symlink
        } else if (mode & S_IFSOCK) != 0 {
            // Socket (not implemented in AIiX yet)
            self.colors.socket
        } else if (mode & S_IFIFO) != 0 {
            // Pipe (not implemented in AIiX yet)
            self.colors.pipe
        } else if (mode & S_IFBLK) != 0 {
            // Block device (not implemented in AIiX yet)
            self.colors.block_device
        } else if (mode & S_IFCHR) != 0 {
            // Character device (not implemented in AIiX yet)
            self.colors.char_device
        } else {
            // Regular file
            if (mode & S_IXUSR) != 0 || (mode & S_IXGRP) != 0 || (mode & S_IXOTH) != 0 {
                // Executable
                if (mode & S_ISUID) != 0 {
                    // Setuid executable
                    self.colors.setuid
                } else if (mode & S_ISGID) != 0 {
                    // Setgid executable
                    self.colors.setgid
                } else {
                    self.colors.executable
                }
            } else {
                // Non-executable file
                ansi::RESET
            }
        };

        format!("{}{}{}", color, filename, ansi::RESET)
    }

    /// Colorize based on file extension (simplified)
    pub fn colorize_by_extension(&self, filename: &str) -> String {
        if !self.mode.should_use_colors() {
            return filename.to_string();
        }

        // Simple extension-based coloring
        if filename.ends_with(".tar")
            || filename.ends_with(".tgz")
            || filename.ends_with(".gz")
            || filename.ends_with(".bz2")
            || filename.ends_with(".xz")
            || filename.ends_with(".zip")
        {
            format!("{}{}{}", ansi::RED, filename, ansi::RESET)
        } else if filename.ends_with(".c")
            || filename.ends_with(".h")
            || filename.ends_with(".cpp")
            || filename.ends_with(".hpp")
            || filename.ends_with(".rs")
            || filename.ends_with(".py")
        {
            format!("{}{}{}", ansi::GREEN, filename, ansi::RESET)
        } else if filename.ends_with(".txt")
            || filename.ends_with(".md")
            || filename.ends_with(".rst")
        {
            format!("{}{}{}", ansi::WHITE, filename, ansi::RESET)
        } else {
            filename.to_string()
        }
    }
}
