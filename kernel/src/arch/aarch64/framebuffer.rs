//! Raspberry Pi 4 Framebuffer Driver
//!
//! Integrates with HDMI display driver to provide framebuffer access
//! for the graphics subsystem.

use crate::gfx::{Display, GraphicsError};
use super::hdmi;

/// Raspberry Pi 4 framebuffer display
pub struct Rpi4Framebuffer {
    display: Display,
    width: u32,
    height: u32,
    depth: u32,
    pitch: u32,
    initialized: bool,
}

impl Rpi4Framebuffer {
    /// Create a new Raspberry Pi 4 framebuffer
    pub fn new() -> Self {
        Self {
            display: Display::new("Raspberry Pi 4 HDMI", 0, 0, 0),
            width: 0,
            height: 0,
            depth: 0,
            pitch: 0,
            initialized: false,
        }
    }
    
    /// Initialize framebuffer using HDMI display
    pub fn init(&mut self) -> Result<(), GraphicsError> {
        if self.initialized {
            return Ok(());
        }
        
        // Initialize HDMI display if not already initialized
        if !hdmi::is_initialized() {
            if let Err(e) = hdmi::init() {
                error!("Failed to initialize HDMI display: {:?}", e);
                return Err(GraphicsError::DriverError(
                    crate::driver::DriverError::InitializationFailed
                ));
            }
        }
        
        // Get framebuffer information
        let fb_info = hdmi::framebuffer_info()
            .map_err(|e| {
                error!("Failed to get framebuffer info: {:?}", e);
                GraphicsError::DriverError(crate::driver::DriverError::InitializationFailed)
            })?;
        
        // Update display properties
        self.width = fb_info.width;
        self.height = fb_info.height;
        self.depth = fb_info.depth;
        self.pitch = fb_info.pitch;
        
        self.display.width = fb_info.width;
        self.display.height = fb_info.height;
        self.display.bpp = fb_info.depth;
        self.display.pitch = fb_info.pitch;
        
        // Get framebuffer buffer
        let buffer = hdmi::framebuffer_bytes()
            .map_err(|e| {
                error!("Failed to get framebuffer bytes: {:?}", e);
                GraphicsError::DriverError(crate::driver::DriverError::InitializationFailed)
            })?;
        
        // Set framebuffer in display
        // Note: This is unsafe because we're casting &mut [u8] to &'static mut [u8]
        // In production code, we'd need proper lifetime management
        unsafe {
            let static_buffer: &'static mut [u8] = core::slice::from_raw_parts_mut(
                buffer.as_mut_ptr(),
                buffer.len(),
            );
            self.display.set_framebuffer(static_buffer)?;
        }
        
        self.initialized = true;
        
        info!("Raspberry Pi 4 framebuffer initialized: {}x{} @ {}bpp", 
              self.width, self.height, self.depth);
        
        Ok(())
    }
    
    /// Initialize with specific resolution
    pub fn init_with_resolution(&mut self, width: u32, height: u32, depth: u32) -> Result<(), GraphicsError> {
        // For now, we use default HDMI initialization
        // In the future, we could create custom HDMI config
        self.init()
    }
    
    /// Get display reference
    pub fn display(&self) -> &Display {
        &self.display
    }
    
    /// Get mutable display reference
    pub fn display_mut(&mut self) -> &mut Display {
        &mut self.display
    }
    
    /// Check if framebuffer is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
    
    /// Get width
    pub fn width(&self) -> u32 {
        self.width
    }
    
    /// Get height
    pub fn height(&self) -> u32 {
        self.height
    }
    
    /// Get depth (bits per pixel)
    pub fn depth(&self) -> u32 {
        self.depth
    }
    
    /// Get pitch (bytes per row)
    pub fn pitch(&self) -> u32 {
        self.pitch
    }
    
    /// Clear framebuffer with color
    pub fn clear(&self, color: u32) -> Result<(), GraphicsError> {
        if !self.initialized {
            return Err(GraphicsError::NoFramebuffer);
        }
        
        self.display.clear(color)
    }
    
    /// Draw a pixel
    pub fn draw_pixel(&self, x: u32, y: u32, color: u32) -> Result<(), GraphicsError> {
        if !self.initialized {
            return Err(GraphicsError::NoFramebuffer);
        }
        
        self.display.draw_pixel(x, y, color)
    }
    
    /// Draw a rectangle
    pub fn draw_rect(&self, x: u32, y: u32, width: u32, height: u32, color: u32) -> Result<(), GraphicsError> {
        if !self.initialized {
            return Err(GraphicsError::NoFramebuffer);
        }
        
        self.display.draw_rect(x, y, width, height, color)
    }
    
    /// Draw a line
    pub fn draw_line(&self, x1: u32, y1: u32, x2: u32, y2: u32, color: u32) -> Result<(), GraphicsError> {
        if !self.initialized {
            return Err(GraphicsError::NoFramebuffer);
        }
        
        self.display.draw_line(x1, y1, x2, y2, color)
    }
    
    /// Shutdown framebuffer
    pub fn shutdown(&mut self) -> Result<(), GraphicsError> {
        if self.initialized {
            // Shutdown HDMI display
            if let Err(e) = hdmi::shutdown() {
                warn!("Failed to shutdown HDMI display: {:?}", e);
            }
            
            self.initialized = false;
            self.display.framebuffer = None;
            info!("Raspberry Pi 4 framebuffer shutdown");
        }
        
        Ok(())
    }
}

/// Global Raspberry Pi 4 framebuffer instance
static RPI4_FRAMEBUFFER: spin::Mutex<Option<Rpi4Framebuffer>> = spin::Mutex::new(None);

/// Initialize Raspberry Pi 4 framebuffer
pub fn init() -> Result<(), GraphicsError> {
    let mut fb = Rpi4Framebuffer::new();
    fb.init()?;
    
    let mut global_fb = RPI4_FRAMEBUFFER.lock();
    *global_fb = Some(fb);
    
    Ok(())
}

/// Initialize with specific resolution
pub fn init_with_resolution(width: u32, height: u32, depth: u32) -> Result<(), GraphicsError> {
    let mut fb = Rpi4Framebuffer::new();
    fb.init_with_resolution(width, height, depth)?;
    
    let mut global_fb = RPI4_FRAMEBUFFER.lock();
    *global_fb = Some(fb);
    
    Ok(())
}

/// Get display for graphics subsystem
pub fn get_display() -> Result<Display, GraphicsError> {
    let fb = RPI4_FRAMEBUFFER.lock();
    fb.as_ref()
        .ok_or(GraphicsError::NoDisplay)?
        .display()
        .clone()
}

/// Check if framebuffer is initialized
pub fn is_initialized() -> bool {
    let fb = RPI4_FRAMEBUFFER.lock();
    fb.as_ref().map_or(false, |f| f.is_initialized())
}

/// Clear framebuffer
pub fn clear(color: u32) -> Result<(), GraphicsError> {
    let fb = RPI4_FRAMEBUFFER.lock();
    fb.as_ref()
        .ok_or(GraphicsError::NoDisplay)?
        .clear(color)
}

/// Draw a pixel
pub fn draw_pixel(x: u32, y: u32, color: u32) -> Result<(), GraphicsError> {
    let fb = RPI4_FRAMEBUFFER.lock();
    fb.as_ref()
        .ok_or(GraphicsError::NoDisplay)?
        .draw_pixel(x, y, color)
}

/// Draw a rectangle
pub fn draw_rect(x: u32, y: u32, width: u32, height: u32, color: u32) -> Result<(), GraphicsError> {
    let fb = RPI4_FRAMEBUFFER.lock();
    fb.as_ref()
        .ok_or(GraphicsError::NoDisplay)?
        .draw_rect(x, y, width, height, color)
}

/// Draw a line
pub fn draw_line(x1: u32, y1: u32, x2: u32, y2: u32, color: u32) -> Result<(), GraphicsError> {
    let fb = RPI4_FRAMEBUFFER.lock();
    fb.as_ref()
        .ok_or(GraphicsError::NoDisplay)?
        .draw_line(x1, y1, x2, y2, color)
}

/// Get framebuffer information
pub fn get_info() -> Result<(u32, u32, u32, u32), GraphicsError> {
    let fb = RPI4_FRAMEBUFFER.lock();
    let fb_ref = fb.as_ref().ok_or(GraphicsError::NoDisplay)?;
    
    Ok((fb_ref.width(), fb_ref.height(), fb_ref.depth(), fb_ref.pitch()))
}

/// Get framebuffer buffer
pub fn get_buffer() -> Option<&'static mut [u8]> {
    // This is a simplified implementation
    // In production code, we'd need to properly manage the buffer
    None
}

/// Shutdown framebuffer
pub fn shutdown() -> Result<(), GraphicsError> {
    let mut fb = RPI4_FRAMEBUFFER.lock();
    if let Some(ref mut framebuffer) = *fb {
        framebuffer.shutdown()?;
    }
    *fb = None;
    Ok(())
}