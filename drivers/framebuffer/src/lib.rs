#![no_std]

use spin::Mutex;

const FRAMEBUFFER_BASE: usize = 0x4000_0000;
const FRAMEBUFFER_WIDTH: u32 = 1024;
const FRAMEBUFFER_HEIGHT: u32 = 768;
const FRAMEBUFFER_BPP: u32 = 32;

pub struct SimpleFramebuffer {
    base: usize,
    width: u32,
    height: u32,
    bpp: u32,
    pitch: u32,
}

impl SimpleFramebuffer {
    pub fn new(base: usize, width: u32, height: u32, bpp: u32) -> Self {
        let pitch = width * (bpp / 8);
        
        Self {
            base,
            width,
            height,
            bpp,
            pitch,
        }
    }
    
    pub fn init(&self) -> Result<(), FramebufferError> {
        info!("Framebuffer initialized: {}x{} @ {}bpp, pitch={}",
              self.width, self.height, self.bpp, self.pitch);
        
        Ok(())
    }
    
    pub fn clear(&self, color: u32) -> Result<(), FramebufferError> {
        let bytes_per_pixel = (self.bpp / 8) as usize;
        
        for y in 0..self.height {
            for x in 0..self.width {
                let offset = (y * self.pitch + x * bytes_per_pixel as u32) as usize;
                let ptr = (self.base + offset) as *mut u8;
                
                unsafe {
                    match bytes_per_pixel {
                        4 => {
                            *ptr.add(0) = (color >> 24) as u8;
                            *ptr.add(1) = (color >> 16) as u8;
                            *ptr.add(2) = (color >> 8) as u8;
                            *ptr.add(3) = color as u8;
                        }
                        3 => {
                            *ptr.add(0) = (color >> 16) as u8;
                            *ptr.add(1) = (color >> 8) as u8;
                            *ptr.add(2) = color as u8;
                        }
                        2 => {
                            let value = ((color >> 8) & 0xF8) << 8 |
                                       ((color >> 3) & 0xFC) << 3 |
                                       (color & 0x1F);
                            *ptr.add(0) = (value >> 8) as u8;
                            *ptr.add(1) = value as u8;
                        }
                        1 => {
                            *ptr = color as u8;
                        }
                        _ => return Err(FramebufferError::UnsupportedFormat),
                    }
                }
            }
        }
        
        Ok(())
    }
    
    pub fn draw_pixel(&self, x: u32, y: u32, color: u32) -> Result<(), FramebufferError> {
        if x >= self.width || y >= self.height {
            return Err(FramebufferError::OutOfBounds);
        }
        
        let bytes_per_pixel = (self.bpp / 8) as usize;
        let offset = (y * self.pitch + x * bytes_per_pixel as u32) as usize;
        let ptr = (self.base + offset) as *mut u8;
        
        unsafe {
            match bytes_per_pixel {
                4 => {
                    *ptr.add(0) = (color >> 24) as u8;
                    *ptr.add(1) = (color >> 16) as u8;
                    *ptr.add(2) = (color >> 8) as u8;
                    *ptr.add(3) = color as u8;
                }
                3 => {
                    *ptr.add(0) = (color >> 16) as u8;
                    *ptr.add(1) = (color >> 8) as u8;
                    *ptr.add(2) = color as u8;
                }
                2 => {
                    let value = ((color >> 8) & 0xF8) << 8 |
                               ((color >> 3) & 0xFC) << 3 |
                               (color & 0x1F);
                    *ptr.add(0) = (value >> 8) as u8;
                    *ptr.add(1) = value as u8;
                }
                1 => {
                    *ptr = color as u8;
                }
                _ => return Err(FramebufferError::UnsupportedFormat),
            }
        }
        
        Ok(())
    }
    
    pub fn get_buffer(&self) -> &'static mut [u8] {
        let size = (self.height * self.pitch) as usize;
        unsafe {
            core::slice::from_raw_parts_mut(self.base as *mut u8, size)
        }
    }
    
    pub fn width(&self) -> u32 {
        self.width
    }
    
    pub fn height(&self) -> u32 {
        self.height
    }
    
    pub fn bpp(&self) -> u32 {
        self.bpp
    }
    
    pub fn pitch(&self) -> u32 {
        self.pitch
    }
}

#[derive(Debug)]
pub enum FramebufferError {
    UnsupportedFormat,
    OutOfBounds,
    NotInitialized,
}

static FRAMEBUFFER: Mutex<Option<SimpleFramebuffer>> = Mutex::new(None);

pub fn init() {
    info!("Initializing framebuffer...");
    
    let mut fb = FRAMEBUFFER.lock();
    let framebuffer = SimpleFramebuffer::new(
        FRAMEBUFFER_BASE,
        FRAMEBUFFER_WIDTH,
        FRAMEBUFFER_HEIGHT,
        FRAMEBUFFER_BPP,
    );
    
    if framebuffer.init().is_ok() {
        *fb = Some(framebuffer);
        info!("Framebuffer driver initialized");
    } else {
        info!("Failed to initialize framebuffer");
    }
}

pub fn clear(color: u32) -> Result<(), FramebufferError> {
    let fb = FRAMEBUFFER.lock();
    if let Some(ref fb) = *fb {
        fb.clear(color)
    } else {
        Err(FramebufferError::NotInitialized)
    }
}

pub fn draw_pixel(x: u32, y: u32, color: u32) -> Result<(), FramebufferError> {
    let fb = FRAMEBUFFER.lock();
    if let Some(ref fb) = *fb {
        fb.draw_pixel(x, y, color)
    } else {
        Err(FramebufferError::NotInitialized)
    }
}

pub fn get_buffer() -> Option<&'static mut [u8]> {
    let fb = FRAMEBUFFER.lock();
    fb.as_ref().map(|fb| fb.get_buffer())
}

pub fn width() -> Option<u32> {
    let fb = FRAMEBUFFER.lock();
    fb.as_ref().map(|fb| fb.width())
}

pub fn height() -> Option<u32> {
    let fb = FRAMEBUFFER.lock();
    fb.as_ref().map(|fb| fb.height())
}

pub fn bpp() -> Option<u32> {
    let fb = FRAMEBUFFER.lock();
    fb.as_ref().map(|fb| fb.bpp())
}

pub fn pitch() -> Option<u32> {
    let fb = FRAMEBUFFER.lock();
    fb.as_ref().map(|fb| fb.pitch())
}