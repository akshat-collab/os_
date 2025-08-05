use crate::{Color, Point, Rect, framebuffer::Framebuffer, window::Window};
use alloc::vec::Vec;

pub struct Compositor {
    background_color: Color,
}

impl Compositor {
    pub fn new() -> Self {
        Compositor {
            background_color: Color::rgb(50, 50, 80), // Dark blue desktop
        }
    }

    pub fn compose(&self, windows: &[Window], framebuffer: &mut Framebuffer) {
        // Clear the framebuffer with background color
        framebuffer.clear(self.background_color);

        // Draw windows from back to front
        for window in windows.iter().filter(|w| w.is_visible()) {
            self.draw_window(window, framebuffer);
        }
    }

    fn draw_window(&self, window: &Window, framebuffer: &mut Framebuffer) {
        let rect = window.rect();
        
        // Draw window background
        framebuffer.draw_rect(rect, window.background_color());
        
        // Draw window border
        let border_color = if window.is_focused() {
            Color::rgb(100, 150, 255) // Blue for focused
        } else {
            Color::GRAY
        };
        
        self.draw_window_border(rect, border_color, framebuffer);
        
        // Draw title bar
        self.draw_title_bar(window, framebuffer);
    }

    fn draw_window_border(&self, rect: Rect, color: Color, framebuffer: &mut Framebuffer) {
        let border_width = 2;
        
        // Top border
        framebuffer.draw_rect(
            Rect {
                x: rect.x,
                y: rect.y,
                width: rect.width,
                height: border_width,
            },
            color,
        );
        
        // Bottom border
        framebuffer.draw_rect(
            Rect {
                x: rect.x,
                y: rect.y + rect.height as i32 - border_width as i32,
                width: rect.width,
                height: border_width,
            },
            color,
        );
        
        // Left border
        framebuffer.draw_rect(
            Rect {
                x: rect.x,
                y: rect.y,
                width: border_width,
                height: rect.height,
            },
            color,
        );
        
        // Right border
        framebuffer.draw_rect(
            Rect {
                x: rect.x + rect.width as i32 - border_width as i32,
                y: rect.y,
                width: border_width,
                height: rect.height,
            },
            color,
        );
    }

    fn draw_title_bar(&self, window: &Window, framebuffer: &mut Framebuffer) {
        let title_rect = window.title_bar_rect();
        
        let title_color = if window.is_focused() {
            Color::rgb(70, 130, 230)
        } else {
            Color::rgb(150, 150, 150)
        };
        
        framebuffer.draw_rect(title_rect, title_color);
        
        // TODO: Render title text
        // This would require a font rendering system
        
        // Draw close button (simple red square for now)
        let close_button_size = 16;
        let close_button_rect = Rect {
            x: title_rect.x + title_rect.width as i32 - close_button_size as i32 - 5,
            y: title_rect.y + (title_rect.height - close_button_size) as i32 / 2,
            width: close_button_size,
            height: close_button_size,
        };
        
        framebuffer.draw_rect(close_button_rect, Color::RED);
    }

    pub fn set_background_color(&mut self, color: Color) {
        self.background_color = color;
    }
}
