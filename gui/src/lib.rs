#![no_std]

extern crate alloc;

pub mod framebuffer;
pub mod window;
pub mod compositor;
pub mod widgets;
pub mod events;
pub mod renderer;

use alloc::vec::Vec;
use spin::Mutex;
use lazy_static::lazy_static;

pub struct GuiSystem {
    framebuffer: framebuffer::Framebuffer,
    compositor: compositor::Compositor,
    windows: Vec<window::Window>,
    event_queue: events::EventQueue,
}

lazy_static! {
    pub static ref GUI: Mutex<Option<GuiSystem>> = Mutex::new(None);
}

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const BLACK: Color = Color { r: 0, g: 0, b: 0, a: 255 };
    pub const WHITE: Color = Color { r: 255, g: 255, b: 255, a: 255 };
    pub const RED: Color = Color { r: 255, g: 0, b: 0, a: 255 };
    pub const GREEN: Color = Color { r: 0, g: 255, b: 0, a: 255 };
    pub const BLUE: Color = Color { r: 0, g: 0, b: 255, a: 255 };
    pub const GRAY: Color = Color { r: 128, g: 128, b: 128, a: 255 };
    
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
}

pub fn init(width: u32, height: u32) -> Result<(), &'static str> {
    let framebuffer = framebuffer::Framebuffer::new(width, height)?;
    let compositor = compositor::Compositor::new();
    let windows = Vec::new();
    let event_queue = events::EventQueue::new();
    
    let gui_system = GuiSystem {
        framebuffer,
        compositor,
        windows,
        event_queue,
    };
    
    *GUI.lock() = Some(gui_system);
    Ok(())
}

pub fn create_window(title: &str, rect: Rect) -> Result<window::WindowId, &'static str> {
    let mut gui = GUI.lock();
    if let Some(ref mut gui_system) = *gui {
        let window = window::Window::new(title, rect);
        let id = window.id();
        gui_system.windows.push(window);
        Ok(id)
    } else {
        Err("GUI system not initialized")
    }
}

pub fn render_frame() {
    let mut gui = GUI.lock();
    if let Some(ref mut gui_system) = *gui {
        gui_system.compositor.compose(&gui_system.windows, &mut gui_system.framebuffer);
    }
}
