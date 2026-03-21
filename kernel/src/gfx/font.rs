use crate::gfx::{GraphicsError, framebuffer::FramebufferDisplay};

pub struct Font {
    pub width: u32,
    pub height: u32,
    pub data: &'static [u8],
}

impl Font {
    pub fn draw_char(&self, display: &FramebufferDisplay, x: u32, y: u32, ch: char, color: u32) -> Result<(), GraphicsError> {
        let ascii = ch as usize;
        
        if ascii >= 128 {
            return Ok(());
        }
        
        let char_data = &self.data[ascii * self.height as usize * ((self.width + 7) / 8) as usize..];
        
        for row in 0..self.height {
            for col in 0..self.width {
                let byte = char_data[(row * ((self.width + 7) / 8) + col / 8) as usize];
                let bit = byte >> (7 - (col % 8)) & 1;
                
                if bit != 0 {
                    display.draw_pixel(x + col, y + row, color)?;
                }
            }
        }
        
        Ok(())
    }
    
    pub fn draw_string(&self, display: &FramebufferDisplay, x: u32, y: u32, text: &str, color: u32) -> Result<(), GraphicsError> {
        let mut current_x = x;
        
        for ch in text.chars() {
            self.draw_char(display, current_x, y, ch, color)?;
            current_x += self.width;
        }
        
        Ok(())
    }
    
    pub fn measure_string(&self, text: &str) -> u32 {
        text.len() as u32 * self.width
    }
}

pub const FONT_8X8: Font = Font {
    width: 8,
    height: 8,
    data: include_bytes!("font8x8.bin"),
};

pub const FONT_8X16: Font = Font {
    width: 8,
    height: 16,
    data: include_bytes!("font8x16.bin"),
};

pub fn draw_text(display: &FramebufferDisplay, x: u32, y: u32, text: &str, color: u32) -> Result<(), GraphicsError> {
    FONT_8X8.draw_string(display, x, y, text, color)
}

pub fn draw_text_large(display: &FramebufferDisplay, x: u32, y: u32, text: &str, color: u32) -> Result<(), GraphicsError> {
    FONT_8X16.draw_string(display, x, y, text, color)
}