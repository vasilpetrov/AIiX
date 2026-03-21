use spin::Mutex;
use crate::driver::{Driver, DeviceType, DriverError};

pub mod framebuffer;
pub mod font;

static GRAPHICS_MANAGER: Mutex<GraphicsManager> = Mutex::new(GraphicsManager::new());

pub struct Display {
    pub name: &'static str,
    pub driver: Option<Driver>,
    pub width: u32,
    pub height: u32,
    pub bpp: u32,
    pub pitch: u32,
    pub framebuffer: Option<Framebuffer>,
}

pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    pub bpp: u32,
    pub pitch: u32,
    pub buffer: &'static mut [u8],
}

impl Display {
    pub fn new(name: &'static str, width: u32, height: u32, bpp: u32) -> Self {
        Self {
            name,
            driver: None,
            width,
            height,
            bpp,
            pitch: width * (bpp / 8),
            framebuffer: None,
        }
    }
    
    pub fn set_framebuffer(&mut self, buffer: &'static mut [u8]) -> Result<(), GraphicsError> {
        let expected_size = (self.height * self.pitch) as usize;
        
        if buffer.len() < expected_size {
            return Err(GraphicsError::BufferTooSmall);
        }
        
        self.framebuffer = Some(Framebuffer {
            width: self.width,
            height: self.height,
            bpp: self.bpp,
            pitch: self.pitch,
            buffer,
        });
        
        Ok(())
    }
    
    pub fn clear(&self, color: u32) -> Result<(), GraphicsError> {
        if let Some(ref fb) = self.framebuffer {
            let bytes_per_pixel = (self.bpp / 8) as usize;
            
            for y in 0..self.height {
                for x in 0..self.width {
                    let offset = (y * self.pitch + x * bytes_per_pixel as u32) as usize;
                    
                    match bytes_per_pixel {
                        4 => {
                            fb.buffer[offset] = (color >> 24) as u8;
                            fb.buffer[offset + 1] = (color >> 16) as u8;
                            fb.buffer[offset + 2] = (color >> 8) as u8;
                            fb.buffer[offset + 3] = color as u8;
                        }
                        3 => {
                            fb.buffer[offset] = (color >> 16) as u8;
                            fb.buffer[offset + 1] = (color >> 8) as u8;
                            fb.buffer[offset + 2] = color as u8;
                        }
                        2 => {
                            let value = ((color >> 8) & 0xF8) << 8 |
                                       ((color >> 3) & 0xFC) << 3 |
                                       (color & 0x1F);
                            fb.buffer[offset] = (value >> 8) as u8;
                            fb.buffer[offset + 1] = value as u8;
                        }
                        1 => {
                            fb.buffer[offset] = color as u8;
                        }
                        _ => return Err(GraphicsError::UnsupportedFormat),
                    }
                }
            }
            
            Ok(())
        } else {
            Err(GraphicsError::NoFramebuffer)
        }
    }
    
    pub fn draw_pixel(&self, x: u32, y: u32, color: u32) -> Result<(), GraphicsError> {
        if x >= self.width || y >= self.height {
            return Err(GraphicsError::OutOfBounds);
        }
        
        if let Some(ref fb) = self.framebuffer {
            let bytes_per_pixel = (self.bpp / 8) as usize;
            let offset = (y * self.pitch + x * bytes_per_pixel as u32) as usize;
            
            match bytes_per_pixel {
                4 => {
                    fb.buffer[offset] = (color >> 24) as u8;
                    fb.buffer[offset + 1] = (color >> 16) as u8;
                    fb.buffer[offset + 2] = (color >> 8) as u8;
                    fb.buffer[offset + 3] = color as u8;
                }
                3 => {
                    fb.buffer[offset] = (color >> 16) as u8;
                    fb.buffer[offset + 1] = (color >> 8) as u8;
                    fb.buffer[offset + 2] = color as u8;
                }
                2 => {
                    let value = ((color >> 8) & 0xF8) << 8 |
                               ((color >> 3) & 0xFC) << 3 |
                               (color & 0x1F);
                    fb.buffer[offset] = (value >> 8) as u8;
                    fb.buffer[offset + 1] = value as u8;
                }
                1 => {
                    fb.buffer[offset] = color as u8;
                }
                _ => return Err(GraphicsError::UnsupportedFormat),
            }
            
            Ok(())
        } else {
            Err(GraphicsError::NoFramebuffer)
        }
    }
    
    pub fn draw_rect(&self, x: u32, y: u32, width: u32, height: u32, color: u32) -> Result<(), GraphicsError> {
        for dy in 0..height {
            for dx in 0..width {
                self.draw_pixel(x + dx, y + dy, color)?;
            }
        }
        
        Ok(())
    }
    
    pub fn draw_line(&self, x1: u32, y1: u32, x2: u32, y2: u32, color: u32) -> Result<(), GraphicsError> {
        let dx = (x2 as i32 - x1 as i32).abs();
        let dy = -(y2 as i32 - y1 as i32).abs();
        let sx = if x1 < x2 { 1 } else { -1 };
        let sy = if y1 < y2 { 1 } else { -1 };
        let mut err = dx + dy;
        
        let mut x = x1 as i32;
        let mut y = y1 as i32;
        
        loop {
            self.draw_pixel(x as u32, y as u32, color)?;
            
            if x == x2 as i32 && y == y2 as i32 {
                break;
            }
            
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
        
        Ok(())
    }
}

#[derive(Debug)]
pub enum GraphicsError {
    NoDisplay,
    NoFramebuffer,
    BufferTooSmall,
    OutOfBounds,
    UnsupportedFormat,
    DriverError(DriverError),
}

impl From<DriverError> for GraphicsError {
    fn from(err: DriverError) -> Self {
        GraphicsError::DriverError(err)
    }
}

struct GraphicsManager {
    displays: [Option<Display>; 4],
    active_display: Option<usize>,
}

impl GraphicsManager {
    const fn new() -> Self {
        Self {
            displays: [const { None }; 4],
            active_display: None,
        }
    }
    
    fn register_display(&mut self, display: Display) -> Result<usize, GraphicsError> {
        for (i, slot) in self.displays.iter_mut().enumerate() {
            if slot.is_none() {
                *slot = Some(display);
                
                if self.active_display.is_none() {
                    self.active_display = Some(i);
                }
                
                info!("Display '{}' registered ({}x{} @ {}bpp)",
                      self.displays[i].as_ref().unwrap().name,
                      self.displays[i].as_ref().unwrap().width,
                      self.displays[i].as_ref().unwrap().height,
                      self.displays[i].as_ref().unwrap().bpp);
                
                return Ok(i);
            }
        }
        
        Err(GraphicsError::NoDisplay)
    }
    
    fn get_display(&self, index: usize) -> Option<&Display> {
        self.displays.get(index).and_then(|d| d.as_ref())
    }
    
    fn get_active_display(&self) -> Option<&Display> {
        self.active_display.and_then(|i| self.get_display(i))
    }
}

pub fn init() {
    info!("Graphics subsystem initialized");
}

pub fn register_display(display: Display) -> Result<usize, GraphicsError> {
    GRAPHICS_MANAGER.lock().register_display(display)
}

pub fn get_display(index: usize) -> Option<Display> {
    GRAPHICS_MANAGER.lock().get_display(index).cloned()
}

pub fn get_active_display() -> Option<Display> {
    GRAPHICS_MANAGER.lock().get_active_display().cloned()
}

pub fn clear_display(index: usize, color: u32) -> Result<(), GraphicsError> {
    let manager = GRAPHICS_MANAGER.lock();
    let display = manager.get_display(index).ok_or(GraphicsError::NoDisplay)?;
    display.clear(color)
}

pub fn draw_pixel(index: usize, x: u32, y: u32, color: u32) -> Result<(), GraphicsError> {
    let manager = GRAPHICS_MANAGER.lock();
    let display = manager.get_display(index).ok_or(GraphicsError::NoDisplay)?;
    display.draw_pixel(x, y, color)
}

pub fn draw_rect(index: usize, x: u32, y: u32, width: u32, height: u32, color: u32) -> Result<(), GraphicsError> {
    let manager = GRAPHICS_MANAGER.lock();
    let display = manager.get_display(index).ok_or(GraphicsError::NoDisplay)?;
    display.draw_rect(x, y, width, height, color)
}

pub fn draw_line(index: usize, x1: u32, y1: u32, x2: u32, y2: u32, color: u32) -> Result<(), GraphicsError> {
    let manager = GRAPHICS_MANAGER.lock();
    let display = manager.get_display(index).ok_or(GraphicsError::NoDisplay)?;
    display.draw_line(x1, y1, x2, y2, color)
}