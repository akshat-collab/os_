use crate::{Color, Point, Size, Rect};
use alloc::vec::Vec;

pub struct Framebuffer {
    buffer: Vec<u32>,
    width: u32,
    height: u32,
    bytes_per_pixel: usize,
}

impl Framebuffer {
    pub fn new(width: u32, height: u32) -> Result<Self, &'static str> {
        let pixels = (width * height) as usize;
        let mut buffer = Vec::with_capacity(pixels);
        buffer.resize(pixels, 0);
        
        Ok(Framebuffer {
            buffer,
            width,
            height,
            bytes_per_pixel: 4, // RGBA32
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn clear(&mut self, color: Color) {
        let pixel = color_to_u32(color);
        for pixel_ref in &mut self.buffer {
            *pixel_ref = pixel;
        }
    }

    pub fn put_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }
        
        let offset = (y * self.width + x) as usize;
        if offset < self.buffer.len() {
            self.buffer[offset] = color_to_u32(color);
        }
    }

    pub fn draw_rect(&mut self, rect: Rect, color: Color) {
        let x_start = rect.x.max(0) as u32;
        let y_start = rect.y.max(0) as u32;
        let x_end = (rect.x + rect.width as i32).min(self.width as i32) as u32;
        let y_end = (rect.y + rect.height as i32).min(self.height as i32) as u32;

        for y in y_start..y_end {
            for x in x_start..x_end {
                self.put_pixel(x, y, color);
            }
        }
    }

    pub fn draw_line(&mut self, start: Point, end: Point, color: Color) {
        // Simple Bresenham's line algorithm
        let dx = (end.x - start.x).abs();
        let dy = (end.y - start.y).abs();
        let x_inc = if start.x < end.x { 1 } else { -1 };
        let y_inc = if start.y < end.y { 1 } else { -1 };
        let mut error = dx - dy;

        let mut x = start.x;
        let mut y = start.y;

        loop {
            if x >= 0 && y >= 0 && x < self.width as i32 && y < self.height as i32 {
                self.put_pixel(x as u32, y as u32, color);
            }

            if x == end.x && y == end.y {
                break;
            }

            let error2 = 2 * error;
            if error2 > -dy {
                error -= dy;
                x += x_inc;
            }
            if error2 < dx {
                error += dx;
                y += y_inc;
            }
        }
    }

    pub fn blit_to_screen(&self) {
        // TODO: Implement actual blitting to hardware framebuffer
        // This would typically copy our buffer to video memory
    }
}

fn color_to_u32(color: Color) -> u32 {
    ((color.a as u32) << 24) | 
    ((color.r as u32) << 16) | 
    ((color.g as u32) << 8) | 
    (color.b as u32)
}
