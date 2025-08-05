use crate::{Color, Point, Size, Rect};
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WindowId(u64);

impl WindowId {
    fn new() -> Self {
        use core::sync::atomic::{AtomicU64, Ordering};
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        WindowId(NEXT_ID.fetch_add(1, Ordering::Relaxed))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum WindowState {
    Normal,
    Maximized,
    Minimized,
    Fullscreen,
}

pub struct Window {
    id: WindowId,
    title: String,
    rect: Rect,
    state: WindowState,
    visible: bool,
    focused: bool,
    background_color: Color,
    border_color: Color,
    border_width: u32,
    title_bar_height: u32,
}

impl Window {
    pub fn new(title: &str, rect: Rect) -> Self {
        Window {
            id: WindowId::new(),
            title: String::from(title),
            rect,
            state: WindowState::Normal,
            visible: true,
            focused: false,
            background_color: Color::WHITE,
            border_color: Color::GRAY,
            border_width: 2,
            title_bar_height: 30,
        }
    }

    pub fn id(&self) -> WindowId {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn set_title(&mut self, title: &str) {
        self.title = String::from(title);
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn set_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }

    pub fn move_to(&mut self, point: Point) {
        self.rect.x = point.x;
        self.rect.y = point.y;
    }

    pub fn resize(&mut self, size: Size) {
        self.rect.width = size.width;
        self.rect.height = size.height;
    }

    pub fn state(&self) -> WindowState {
        self.state
    }

    pub fn set_state(&mut self, state: WindowState) {
        self.state = state;
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    pub fn background_color(&self) -> Color {
        self.background_color
    }

    pub fn set_background_color(&mut self, color: Color) {
        self.background_color = color;
    }

    pub fn client_rect(&self) -> Rect {
        Rect {
            x: self.rect.x + self.border_width as i32,
            y: self.rect.y + self.title_bar_height as i32 + self.border_width as i32,
            width: self.rect.width - 2 * self.border_width,
            height: self.rect.height - self.title_bar_height - 2 * self.border_width,
        }
    }

    pub fn title_bar_rect(&self) -> Rect {
        Rect {
            x: self.rect.x,
            y: self.rect.y,
            width: self.rect.width,
            height: self.title_bar_height,
        }
    }

    pub fn contains_point(&self, point: Point) -> bool {
        point.x >= self.rect.x &&
        point.x < self.rect.x + self.rect.width as i32 &&
        point.y >= self.rect.y &&
        point.y < self.rect.y + self.rect.height as i32
    }

    pub fn title_bar_contains_point(&self, point: Point) -> bool {
        let title_rect = self.title_bar_rect();
        point.x >= title_rect.x &&
        point.x < title_rect.x + title_rect.width as i32 &&
        point.y >= title_rect.y &&
        point.y < title_rect.y + title_rect.height as i32
    }
}
