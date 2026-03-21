//! HDMI Display Test for Raspberry Pi 4
//!
//! This test demonstrates HDMI output capabilities including:
//! 1. Display initialization
//! 2. Basic drawing primitives
//! 3. Font rendering
//! 4. Color gradients

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use libos::{println, exit};

/// Test patterns for HDMI display
mod test_patterns {
    use crate::kernel::arch::aarch64::framebuffer;
    
    /// Draw color bars test pattern
    pub fn draw_color_bars() -> Result<(), crate::kernel::gfx::GraphicsError> {
        let (width, height, _, _) = framebuffer::get_info()?;
        
        // Calculate bar width
        let bar_width = width / 8;
        
        // Define colors (RGB)
        let colors = [
            0xFF0000, // Red
            0x00FF00, // Green
            0x0000FF, // Blue
            0xFFFF00, // Yellow
            0xFF00FF, // Magenta
            0x00FFFF, // Cyan
            0xFFFFFF, // White
            0x000000, // Black
        ];
        
        // Draw color bars
        for (i, &color) in colors.iter().enumerate() {
            let x_start = i as u32 * bar_width;
            let x_end = x_start + bar_width;
            
            framebuffer::draw_rect(x_start, 0, bar_width, height, color)?;
        }
        
        Ok(())
    }
    
    /// Draw gradient test pattern
    pub fn draw_gradient() -> Result<(), crate::kernel::gfx::GraphicsError> {
        let (width, height, _, _) = framebuffer::get_info()?;
        
        // Draw horizontal gradient
        for x in 0..width {
            let intensity = (x as f32 / width as f32 * 255.0) as u32;
            let color = (intensity << 16) | (intensity << 8) | intensity;
            
            framebuffer::draw_line(x, 0, x, height, color)?;
        }
        
        Ok(())
    }
    
    /// Draw grid pattern
    pub fn draw_grid() -> Result<(), crate::kernel::gfx::GraphicsError> {
        let (width, height, _, _) = framebuffer::get_info()?;
        
        // Draw vertical lines
        for x in (0..width).step_by(50) {
            framebuffer::draw_line(x, 0, x, height, 0x404040)?;
        }
        
        // Draw horizontal lines
        for y in (0..height).step_by(50) {
            framebuffer::draw_line(0, y, width, y, 0x404040)?;
        }
        
        Ok(())
    }
    
    /// Draw circles pattern
    pub fn draw_circles() -> Result<(), crate::kernel::gfx::GraphicsError> {
        let (width, height, _, _) = framebuffer::get_info()?;
        
        let center_x = width / 2;
        let center_y = height / 2;
        let max_radius = width.min(height) / 2;
        
        // Draw concentric circles
        for r in (10..max_radius).step_by(30) {
            let color = match (r / 30) % 3 {
                0 => 0xFF0000, // Red
                1 => 0x00FF00, // Green
                2 => 0x0000FF, // Blue
                _ => 0xFFFFFF,
            };
            
            // Draw circle using line approximation
            for angle in 0..360 {
                let rad = (angle as f32).to_radians();
                let x1 = center_x + (r as f32 * rad.cos()) as u32;
                let y1 = center_y + (r as f32 * rad.sin()) as u32;
                let x2 = center_x + (r as f32 * (rad + 0.1).cos()) as u32;
                let y2 = center_y + (r as f32 * (rad + 0.1).sin()) as u32;
                
                framebuffer::draw_line(x1, y1, x2, y2, color)?;
            }
        }
        
        Ok(())
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("HDMI Display Test Starting...");
    
    // Check if HDMI is initialized
    if !crate::kernel::arch::aarch64::framebuffer::is_initialized() {
        println!("ERROR: HDMI display not initialized!");
        println!("Make sure HDMI is connected and configured in config.txt");
        exit(1);
    }
    
    println!("HDMI Display Test:");
    println!("1. Clearing screen...");
    
    // Clear screen with dark gray
    if let Err(e) = crate::kernel::arch::aarch64::framebuffer::clear(0x202020) {
        println!("ERROR: Failed to clear screen: {:?}", e);
        exit(1);
    }
    
    // Get display info
    match crate::kernel::arch::aarch64::framebuffer::get_info() {
        Ok((width, height, depth, pitch)) => {
            println!("Display Info:");
            println!("  Resolution: {}x{}", width, height);
            println!("  Depth: {}bpp", depth);
            println!("  Pitch: {} bytes", pitch);
        }
        Err(e) => {
            println!("ERROR: Failed to get display info: {:?}", e);
            exit(1);
        }
    }
    
    println!("2. Drawing test patterns...");
    
    // Test 1: Color bars
    println!("  Drawing color bars...");
    if let Err(e) = test_patterns::draw_color_bars() {
        println!("  WARNING: Failed to draw color bars: {:?}", e);
    }
    
    // Small delay
    for _ in 0..10000000 {}
    
    // Clear screen
    crate::kernel::arch::aarch64::framebuffer::clear(0x000000).ok();
    
    // Test 2: Gradient
    println!("  Drawing gradient...");
    if let Err(e) = test_patterns::draw_gradient() {
        println!("  WARNING: Failed to draw gradient: {:?}", e);
    }
    
    // Small delay
    for _ in 0..10000000 {}
    
    // Clear screen
    crate::kernel::arch::aarch64::framebuffer::clear(0x000000).ok();
    
    // Test 3: Grid
    println!("  Drawing grid...");
    if let Err(e) = test_patterns::draw_grid() {
        println!("  WARNING: Failed to draw grid: {:?}", e);
    }
    
    // Small delay
    for _ in 0..10000000 {}
    
    // Clear screen
    crate::kernel::arch::aarch64::framebuffer::clear(0x000000).ok();
    
    // Test 4: Circles
    println!("  Drawing circles...");
    if let Err(e) = test_patterns::draw_circles() {
        println!("  WARNING: Failed to draw circles: {:?}", e);
    }
    
    println!("3. Drawing text demonstration...");
    
    // Get display dimensions
    let (width, height, _, _) = match crate::kernel::arch::aarch64::framebuffer::get_info() {
        Ok(info) => info,
        Err(e) => {
            println!("ERROR: Failed to get display info: {:?}", e);
            exit(1);
        }
    };
    
    // Draw centered text box
    let box_width = 400;
    let box_height = 200;
    let box_x = (width - box_width) / 2;
    let box_y = (height - box_height) / 2;
    
    // Draw box background
    crate::kernel::arch::aarch64::framebuffer::draw_rect(
        box_x, box_y, box_width, box_height, 0x303030
    ).ok();
    
    // Draw box border
    crate::kernel::arch::aarch64::framebuffer::draw_rect(
        box_x, box_y, box_width, 2, 0xFFFFFF
    ).ok(); // Top
    crate::kernel::arch::aarch64::framebuffer::draw_rect(
        box_x, box_y + box_height - 2, box_width, 2, 0xFFFFFF
    ).ok(); // Bottom
    crate::kernel::arch::aarch64::framebuffer::draw_rect(
        box_x, box_y, 2, box_height, 0xFFFFFF
    ).ok(); // Left
    crate::kernel::arch::aarch64::framebuffer::draw_rect(
        box_x + box_width - 2, box_y, 2, box_height, 0xFFFFFF
    ).ok(); // Right
    
    println!("HDMI Display Test Complete!");
    println!("Check HDMI output for test patterns.");
    println!("Press any key in serial console to exit...");
    
    // Wait for key press
    loop {
        if let Some(_) = crate::kernel::arch::aarch64::getchar() {
            break;
        }
    }
    
    println!("Exiting HDMI test...");
    
    // Clear screen to black before exit
    crate::kernel::arch::aarch64::framebuffer::clear(0x000000).ok();
    
    exit(0);
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("HDMI Test Panic: {}", info);
    exit(1);
}