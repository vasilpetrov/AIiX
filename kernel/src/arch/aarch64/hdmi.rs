//! Raspberry Pi 4 HDMI Display Driver
//!
//! Handles HDMI display initialization, configuration, and framebuffer management
//! using the mailbox protocol to communicate with the VideoCore GPU.

use spin::Mutex;
use alloc::vec::Vec;

use super::mailbox::{Mailbox, MailboxError, FramebufferInfo, PixelOrder};
use super::rpi4_memory;

/// HDMI display configuration
#[derive(Debug, Clone)]
pub struct HdmiConfig {
    /// Display width in pixels
    pub width: u32,
    
    /// Display height in pixels
    pub height: u32,
    
    /// Bits per pixel (8, 16, 24, 32)
    pub depth: u32,
    
    /// Pixel order (RGB or BGR)
    pub pixel_order: PixelOrder,
    
    /// Virtual width (for double buffering)
    pub virtual_width: u32,
    
    /// Virtual height (for double buffering)
    pub virtual_height: u32,
    
    /// Virtual X offset
    pub virtual_x: u32,
    
    /// Virtual Y offset
    pub virtual_y: u32,
    
    /// Overscan left
    pub overscan_left: u32,
    
    /// Overscan right
    pub overscan_right: u32,
    
    /// Overscan top
    pub overscan_top: u32,
    
    /// Overscan bottom
    pub overscan_bottom: u32,
}

impl Default for HdmiConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            depth: 32,
            pixel_order: PixelOrder::RGB,
            virtual_width: 1920,
            virtual_height: 1080,
            virtual_x: 0,
            virtual_y: 0,
            overscan_left: 0,
            overscan_right: 0,
            overscan_top: 0,
            overscan_bottom: 0,
        }
    }
}

impl HdmiConfig {
    /// Create configuration for 1080p display
    pub fn hdmi_1080p() -> Self {
        Self {
            width: 1920,
            height: 1080,
            depth: 32,
            pixel_order: PixelOrder::RGB,
            virtual_width: 1920,
            virtual_height: 1080,
            virtual_x: 0,
            virtual_y: 0,
            overscan_left: 0,
            overscan_right: 0,
            overscan_top: 0,
            overscan_bottom: 0,
        }
    }
    
    /// Create configuration for 720p display
    pub fn hdmi_720p() -> Self {
        Self {
            width: 1280,
            height: 720,
            depth: 32,
            pixel_order: PixelOrder::RGB,
            virtual_width: 1280,
            virtual_height: 720,
            virtual_x: 0,
            virtual_y: 0,
            overscan_left: 0,
            overscan_right: 0,
            overscan_top: 0,
            overscan_bottom: 0,
        }
    }
    
    /// Create configuration for 480p display
    pub fn hdmi_480p() -> Self {
        Self {
            width: 640,
            height: 480,
            depth: 32,
            pixel_order: PixelOrder::RGB,
            virtual_width: 640,
            virtual_height: 480,
            virtual_x: 0,
            virtual_y: 0,
            overscan_left: 0,
            overscan_right: 0,
            overscan_top: 0,
            overscan_bottom: 0,
        }
    }
    
    /// Parse configuration from config.txt format
    pub fn from_config_txt(config_text: &str) -> Self {
        let mut config = Self::default();
        
        for line in config_text.lines() {
            let line = line.trim();
            
            // Skip comments and empty lines
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            
            // Parse key-value pairs
            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim();
                
                match key {
                    "hdmi_group" => {
                        // HDMI group (1=CEA, 2=DMT)
                        // We don't need to store this for now
                    }
                    "hdmi_mode" => {
                        // HDMI mode
                        // We don't need to store this for now
                    }
                    "hdmi_cvt" => {
                        // Custom video timing
                        if let Some(params) = Self::parse_hdmi_cvt(value) {
                            config.width = params.0;
                            config.height = params.1;
                        }
                    }
                    "framebuffer_width" => {
                        if let Ok(width) = value.parse() {
                            config.width = width;
                        }
                    }
                    "framebuffer_height" => {
                        if let Ok(height) = value.parse() {
                            config.height = height;
                        }
                    }
                    "framebuffer_depth" => {
                        if let Ok(depth) = value.parse() {
                            config.depth = depth;
                        }
                    }
                    "disable_overscan" => {
                        if value == "1" {
                            config.overscan_left = 0;
                            config.overscan_right = 0;
                            config.overscan_top = 0;
                            config.overscan_bottom = 0;
                        }
                    }
                    "overscan_left" => {
                        if let Ok(val) = value.parse() {
                            config.overscan_left = val;
                        }
                    }
                    "overscan_right" => {
                        if let Ok(val) = value.parse() {
                            config.overscan_right = val;
                        }
                    }
                    "overscan_top" => {
                        if let Ok(val) = value.parse() {
                            config.overscan_top = val;
                        }
                    }
                    "overscan_bottom" => {
                        if let Ok(val) = value.parse() {
                            config.overscan_bottom = val;
                        }
                    }
                    _ => {
                        // Ignore other settings
                    }
                }
            }
        }
        
        config
    }
    
    /// Parse hdmi_cvt parameter
    fn parse_hdmi_cvt(value: &str) -> Option<(u32, u32)> {
        let parts: Vec<&str> = value.split_whitespace().collect();
        if parts.len() >= 2 {
            if let (Ok(width), Ok(height)) = (parts[0].parse(), parts[1].parse()) {
                return Some((width, height));
            }
        }
        None
    }
}

/// HDMI display errors
#[derive(Debug)]
pub enum HdmiError {
    /// Mailbox error
    Mailbox(MailboxError),
    
    /// Invalid configuration
    InvalidConfig,
    
    /// Framebuffer not allocated
    NoFramebuffer,
    
    /// Display not initialized
    NotInitialized,
}

impl From<MailboxError> for HdmiError {
    fn from(err: MailboxError) -> Self {
        HdmiError::Mailbox(err)
    }
}

/// HDMI display driver
pub struct HdmiDisplay {
    mailbox: Mailbox,
    config: HdmiConfig,
    framebuffer: Option<FramebufferInfo>,
    initialized: bool,
}

impl HdmiDisplay {
    /// Create a new HDMI display instance
    pub fn new() -> Result<Self, HdmiError> {
        let mailbox = super::mailbox::init()?;
        
        Ok(Self {
            mailbox,
            config: HdmiConfig::default(),
            framebuffer: None,
            initialized: false,
        })
    }
    
    /// Initialize display with configuration
    pub fn init(&mut self, config: HdmiConfig) -> Result<(), HdmiError> {
        self.config = config;
        
        info!("Initializing HDMI display: {}x{} @ {}bpp", 
              self.config.width, self.config.height, self.config.depth);
        
        // Get physical display size
        let (physical_width, physical_height) = self.mailbox.get_physical_size()?;
        info!("Physical display size: {}x{}", physical_width, physical_height);
        
        // Set physical display size
        self.mailbox.set_physical_size(self.config.width, self.config.height)?;
        
        // Set virtual buffer size
        self.mailbox.set_virtual_size(self.config.virtual_width, self.config.virtual_height)?;
        
        // Set depth
        self.mailbox.set_depth(self.config.depth)?;
        
        // Set pixel order
        self.mailbox.set_pixel_order(self.config.pixel_order)?;
        
        // Allocate framebuffer
        let fb_info = self.mailbox.allocate_framebuffer(
            self.config.width,
            self.config.height,
            self.config.depth,
        )?;
        
        self.framebuffer = Some(fb_info);
        self.initialized = true;
        
        info!("HDMI display initialized:");
        info!("  Resolution: {}x{}", fb_info.width, fb_info.height);
        info!("  Depth: {}bpp", fb_info.depth);
        info!("  Pitch: {} bytes", fb_info.pitch);
        info!("  Address: 0x{:08x}", fb_info.address);
        info!("  Size: {} bytes", fb_info.size);
        
        Ok(())
    }
    
    /// Initialize with default configuration
    pub fn init_default(&mut self) -> Result<(), HdmiError> {
        self.init(HdmiConfig::default())
    }
    
    /// Initialize with 1080p configuration
    pub fn init_1080p(&mut self) -> Result<(), HdmiError> {
        self.init(HdmiConfig::hdmi_1080p())
    }
    
    /// Initialize with 720p configuration
    pub fn init_720p(&mut self) -> Result<(), HdmiError> {
        self.init(HdmiConfig::hdmi_720p())
    }
    
    /// Initialize with 480p configuration
    pub fn init_480p(&mut self) -> Result<(), HdmiError> {
        self.init(HdmiConfig::hdmi_480p())
    }
    
    /// Get framebuffer information
    pub fn framebuffer_info(&self) -> Result<FramebufferInfo, HdmiError> {
        self.framebuffer.ok_or(HdmiError::NoFramebuffer)
    }
    
    /// Get framebuffer address
    pub fn framebuffer_address(&self) -> Result<usize, HdmiError> {
        Ok(self.framebuffer_info()?.address)
    }
    
    /// Get framebuffer size
    pub fn framebuffer_size(&self) -> Result<usize, HdmiError> {
        Ok(self.framebuffer_info()?.size)
    }
    
    /// Get framebuffer as byte slice
    pub fn framebuffer_bytes(&self) -> Result<&'static mut [u8], HdmiError> {
        let fb_info = self.framebuffer_info()?;
        
        unsafe {
            Ok(core::slice::from_raw_parts_mut(
                fb_info.address as *mut u8,
                fb_info.size,
            ))
        }
    }
    
    /// Clear framebuffer with color
    pub fn clear(&self, color: u32) -> Result<(), HdmiError> {
        if !self.initialized {
            return Err(HdmiError::NotInitialized);
        }
        
        let fb_info = self.framebuffer_info()?;
        let bytes_per_pixel = (fb_info.depth / 8) as usize;
        
        unsafe {
            let buffer = core::slice::from_raw_parts_mut(
                fb_info.address as *mut u8,
                fb_info.size,
            );
            
            for y in 0..fb_info.height {
                for x in 0..fb_info.width {
                    let offset = (y * fb_info.pitch + x * bytes_per_pixel as u32) as usize;
                    
                    match bytes_per_pixel {
                        4 => {
                            buffer[offset] = (color >> 24) as u8;
                            buffer[offset + 1] = (color >> 16) as u8;
                            buffer[offset + 2] = (color >> 8) as u8;
                            buffer[offset + 3] = color as u8;
                        }
                        3 => {
                            buffer[offset] = (color >> 16) as u8;
                            buffer[offset + 1] = (color >> 8) as u8;
                            buffer[offset + 2] = color as u8;
                        }
                        2 => {
                            let value = ((color >> 8) & 0xF8) << 8 |
                                       ((color >> 3) & 0xFC) << 3 |
                                       (color & 0x1F);
                            buffer[offset] = (value >> 8) as u8;
                            buffer[offset + 1] = value as u8;
                        }
                        1 => {
                            buffer[offset] = color as u8;
                        }
                        _ => return Err(HdmiError::InvalidConfig),
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Draw a pixel
    pub fn draw_pixel(&self, x: u32, y: u32, color: u32) -> Result<(), HdmiError> {
        if !self.initialized {
            return Err(HdmiError::NotInitialized);
        }
        
        let fb_info = self.framebuffer_info()?;
        
        if x >= fb_info.width || y >= fb_info.height {
            return Ok(()); // Silently ignore out-of-bounds
        }
        
        let bytes_per_pixel = (fb_info.depth / 8) as usize;
        let offset = (y * fb_info.pitch + x * bytes_per_pixel as u32) as usize;
        
        unsafe {
            let buffer = core::slice::from_raw_parts_mut(
                fb_info.address as *mut u8,
                fb_info.size,
            );
            
            match bytes_per_pixel {
                4 => {
                    buffer[offset] = (color >> 24) as u8;
                    buffer[offset + 1] = (color >> 16) as u8;
                    buffer[offset + 2] = (color >> 8) as u8;
                    buffer[offset + 3] = color as u8;
                }
                3 => {
                    buffer[offset] = (color >> 16) as u8;
                    buffer[offset + 1] = (color >> 8) as u8;
                    buffer[offset + 2] = color as u8;
                }
                2 => {
                    let value = ((color >> 8) & 0xF8) << 8 |
                               ((color >> 3) & 0xFC) << 3 |
                               (color & 0x1F);
                    buffer[offset] = (value >> 8) as u8;
                    buffer[offset + 1] = value as u8;
                }
                1 => {
                    buffer[offset] = color as u8;
                }
                _ => return Err(HdmiError::InvalidConfig),
            }
        }
        
        Ok(())
    }
    
    /// Check if display is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
    
    /// Get current configuration
    pub fn config(&self) -> &HdmiConfig {
        &self.config
    }
    
    /// Shutdown display
    pub fn shutdown(&mut self) -> Result<(), HdmiError> {
        if self.initialized {
            self.mailbox.release_framebuffer()?;
            self.framebuffer = None;
            self.initialized = false;
            info!("HDMI display shutdown");
        }
        Ok(())
    }
}

/// Global HDMI display instance
static HDMI_DISPLAY: Mutex<Option<HdmiDisplay>> = Mutex::new(None);

/// Initialize HDMI display with default configuration
pub fn init() -> Result<(), HdmiError> {
    let mut display = HdmiDisplay::new()?;
    display.init_default()?;
    
    let mut hdmi = HDMI_DISPLAY.lock();
    *hdmi = Some(display);
    
    Ok(())
}

/// Initialize HDMI display with specific configuration
pub fn init_with_config(config: HdmiConfig) -> Result<(), HdmiError> {
    let mut display = HdmiDisplay::new()?;
    display.init(config)?;
    
    let mut hdmi = HDMI_DISPLAY.lock();
    *hdmi = Some(display);
    
    Ok(())
}

/// Initialize HDMI display from config.txt content
pub fn init_from_config_txt(config_text: &str) -> Result<(), HdmiError> {
    let config = HdmiConfig::from_config_txt(config_text);
    init_with_config(config)
}

/// Get framebuffer information
pub fn framebuffer_info() -> Result<FramebufferInfo, HdmiError> {
    let hdmi = HDMI_DISPLAY.lock();
    hdmi.as_ref()
        .ok_or(HdmiError::NotInitialized)?
        .framebuffer_info()
}

/// Get framebuffer address
pub fn framebuffer_address() -> Result<usize, HdmiError> {
    let hdmi = HDMI_DISPLAY.lock();
    hdmi.as_ref()
        .ok_or(HdmiError::NotInitialized)?
        .framebuffer_address()
}

/// Get framebuffer as byte slice
pub fn framebuffer_bytes() -> Result<&'static mut [u8], HdmiError> {
    let hdmi = HDMI_DISPLAY.lock();
    // Note: This is unsafe because we're returning a mutable reference
    // from inside a Mutex guard. In production code, we'd need a different approach.
    hdmi.as_ref()
        .ok_or(HdmiError::NotInitialized)?
        .framebuffer_bytes()
}

/// Clear display with color
pub fn clear(color: u32) -> Result<(), HdmiError> {
    let hdmi = HDMI_DISPLAY.lock();
    hdmi.as_ref()
        .ok_or(HdmiError::NotInitialized)?
        .clear(color)
}

/// Draw a pixel
pub fn draw_pixel(x: u32, y: u32, color: u32) -> Result<(), HdmiError> {
    let hdmi = HDMI_DISPLAY.lock();
    hdmi.as_ref()
        .ok_or(HdmiError::NotInitialized)?
        .draw_pixel(x, y, color)
}

/// Check if HDMI display is initialized
pub fn is_initialized() -> bool {
    let hdmi = HDMI_DISPLAY.lock();
    hdmi.as_ref().map_or(false, |d| d.is_initialized())
}

/// Shutdown HDMI display
pub fn shutdown() -> Result<(), HdmiError> {
    let mut hdmi = HDMI_DISPLAY.lock();
    if let Some(ref mut display) = *hdmi {
        display.shutdown()?;
    }
    *hdmi = None;
    Ok(())
}