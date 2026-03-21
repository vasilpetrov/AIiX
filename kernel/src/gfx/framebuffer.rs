use crate::gfx::{Display, GraphicsError};

pub struct FramebufferInfo {
    pub width: u32,
    pub height: u32,
    pub bpp: u32,
    pub pitch: u32,
    pub red_mask: u32,
    pub green_mask: u32,
    pub blue_mask: u32,
    pub alpha_mask: u32,
    pub red_shift: u32,
    pub green_shift: u32,
    pub blue_shift: u32,
    pub alpha_shift: u32,
}

impl FramebufferInfo {
    pub const fn new(width: u32, height: u32, bpp: u32) -> Self {
        let (red_mask, green_mask, blue_mask, alpha_mask,
             red_shift, green_shift, blue_shift, alpha_shift) = match bpp {
            32 => (0x00FF0000, 0x0000FF00, 0x000000FF, 0xFF000000,
                   16, 8, 0, 24),
            24 => (0x00FF0000, 0x0000FF00, 0x000000FF, 0x00000000,
                   16, 8, 0, 0),
            16 => (0x0000F800, 0x000007E0, 0x0000001F, 0x00000000,
                   11, 5, 0, 0),
            8 => (0x000000E0, 0x0000001C, 0x00000003, 0x00000000,
                   5, 2, 0, 0),
            _ => (0, 0, 0, 0, 0, 0, 0, 0),
        };
        
        Self {
            width,
            height,
            bpp,
            pitch: width * (bpp / 8),
            red_mask,
            green_mask,
            blue_mask,
            alpha_mask,
            red_shift,
            green_shift,
            blue_shift,
            alpha_shift,
        }
    }
    
    pub fn rgb(&self, r: u8, g: u8, b: u8) -> u32 {
        let r = (r as u32) << self.red_shift;
        let g = (g as u32) << self.green_shift;
        let b = (b as u32) << self.blue_shift;
        
        r | g | b
    }
    
    pub fn rgba(&self, r: u8, g: u8, b: u8, a: u8) -> u32 {
        let rgb = self.rgb(r, g, b);
        let a = (a as u32) << self.alpha_shift;
        
        rgb | a
    }
    
    pub fn from_color(&self, color: u32) -> (u8, u8, u8, u8) {
        let r = ((color & self.red_mask) >> self.red_shift) as u8;
        let g = ((color & self.green_mask) >> self.green_shift) as u8;
        let b = ((color & self.blue_mask) >> self.blue_shift) as u8;
        let a = ((color & self.alpha_mask) >> self.alpha_shift) as u8;
        
        (r, g, b, a)
    }
}

pub struct FramebufferDisplay {
    display: Display,
    info: FramebufferInfo,
}

impl FramebufferDisplay {
    pub fn new(name: &'static str, width: u32, height: u32, bpp: u32) -> Self {
        let info = FramebufferInfo::new(width, height, bpp);
        let display = Display::new(name, width, height, bpp);
        
        Self {
            display,
            info,
        }
    }
    
    pub fn set_buffer(&mut self, buffer: &'static mut [u8]) -> Result<(), GraphicsError> {
        self.display.set_framebuffer(buffer)
    }
    
    pub fn clear(&self, color: u32) -> Result<(), GraphicsError> {
        self.display.clear(color)
    }
    
    pub fn draw_pixel(&self, x: u32, y: u32, color: u32) -> Result<(), GraphicsError> {
        self.display.draw_pixel(x, y, color)
    }
    
    pub fn draw_rect(&self, x: u32, y: u32, width: u32, height: u32, color: u32) -> Result<(), GraphicsError> {
        self.display.draw_rect(x, y, width, height, color)
    }
    
    pub fn draw_line(&self, x1: u32, y1: u32, x2: u32, y2: u32, color: u32) -> Result<(), GraphicsError> {
        self.display.draw_line(x1, y1, x2, y2, color)
    }
    
    pub fn draw_circle(&self, cx: u32, cy: u32, radius: u32, color: u32) -> Result<(), GraphicsError> {
        let mut x = radius as i32;
        let mut y = 0;
        let mut err = 0;
        
        while x >= y {
            self.draw_pixel((cx as i32 + x) as u32, (cy as i32 + y) as u32, color)?;
            self.draw_pixel((cx as i32 + y) as u32, (cy as i32 + x) as u32, color)?;
            self.draw_pixel((cx as i32 - y) as u32, (cy as i32 + x) as u32, color)?;
            self.draw_pixel((cx as i32 - x) as u32, (cy as i32 + y) as u32, color)?;
            self.draw_pixel((cx as i32 - x) as u32, (cy as i32 - y) as u32, color)?;
            self.draw_pixel((cx as i32 - y) as u32, (cy as i32 - x) as u32, color)?;
            self.draw_pixel((cx as i32 + y) as u32, (cy as i32 - x) as u32, color)?;
            self.draw_pixel((cx as i32 + x) as u32, (cy as i32 - y) as u32, color)?;
            
            y += 1;
            err += 1 + 2 * y;
            if 2 * (err - x) + 1 > 0 {
                x -= 1;
                err += 1 - 2 * x;
            }
        }
        
        Ok(())
    }
    
    pub fn fill_circle(&self, cx: u32, cy: u32, radius: u32, color: u32) -> Result<(), GraphicsError> {
        for y in 0..radius {
            let x = ((radius * radius - y * y) as f32).sqrt() as u32;
            self.draw_line(cx - x, cy + y, cx + x, cy + y, color)?;
            self.draw_line(cx - x, cy - y, cx + x, cy - y, color)?;
        }
        
        Ok(())
    }
    
    pub fn draw_triangle(&self, x1: u32, y1: u32, x2: u32, y2: u32, x3: u32, y3: u32, color: u32) -> Result<(), GraphicsError> {
        self.draw_line(x1, y1, x2, y2, color)?;
        self.draw_line(x2, y2, x3, y3, color)?;
        self.draw_line(x3, y3, x1, y1, color)?;
        
        Ok(())
    }
    
    pub fn fill_triangle(&self, x1: u32, y1: u32, x2: u32, y2: u32, x3: u32, y3: u32, color: u32) -> Result<(), GraphicsError> {
        let mut vertices = [(x1 as i32, y1 as i32), (x2 as i32, y2 as i32), (x3 as i32, y3 as i32)];
        
        vertices.sort_by(|a, b| a.1.cmp(&b.1));
        
        let (v1, v2, v3) = (vertices[0], vertices[1], vertices[2]);
        
        if v2.1 == v3.1 {
            self.fill_bottom_flat_triangle(v1, v2, v3, color)?;
        } else if v1.1 == v2.1 {
            self.fill_top_flat_triangle(v1, v2, v3, color)?;
        } else {
            let v4 = (
                (v1.0 as f32 + (v2.1 - v1.1) as f32 / (v3.1 - v1.1) as f32 * (v3.0 - v1.0) as f32) as i32,
                v2.1
            );
            
            self.fill_bottom_flat_triangle(v1, v2, v4, color)?;
            self.fill_top_flat_triangle(v2, v4, v3, color)?;
        }
        
        Ok(())
    }
    
    fn fill_bottom_flat_triangle(&self, v1: (i32, i32), v2: (i32, i32), v3: (i32, i32), color: u32) -> Result<(), GraphicsError> {
        let invslope1 = (v2.0 - v1.0) as f32 / (v2.1 - v1.1) as f32;
        let invslope2 = (v3.0 - v1.0) as f32 / (v3.1 - v1.1) as f32;
        
        let mut curx1 = v1.0 as f32;
        let mut curx2 = v1.0 as f32;
        
        for scanline_y in v1.1..=v2.1 {
            self.draw_line(curx1 as u32, scanline_y as u32, curx2 as u32, scanline_y as u32, color)?;
            curx1 += invslope1;
            curx2 += invslope2;
        }
        
        Ok(())
    }
    
    fn fill_top_flat_triangle(&self, v1: (i32, i32), v2: (i32, i32), v3: (i32, i32), color: u32) -> Result<(), GraphicsError> {
        let invslope1 = (v3.0 - v1.0) as f32 / (v3.1 - v1.1) as f32;
        let invslope2 = (v3.0 - v2.0) as f32 / (v3.1 - v2.1) as f32;
        
        let mut curx1 = v3.0 as f32;
        let mut curx2 = v3.0 as f32;
        
        for scanline_y in (v1.1..=v3.1).rev() {
            self.draw_line(curx1 as u32, scanline_y as u32, curx2 as u32, scanline_y as u32, color)?;
            curx1 -= invslope1;
            curx2 -= invslope2;
        }
        
        Ok(())
    }
    
    pub fn info(&self) -> &FramebufferInfo {
        &self.info
    }
    
    pub fn width(&self) -> u32 {
        self.display.width
    }
    
    pub fn height(&self) -> u32 {
        self.display.height
    }
    
    pub fn bpp(&self) -> u32 {
        self.display.bpp
    }
}