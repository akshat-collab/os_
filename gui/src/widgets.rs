use crate::{Color, Point, Rect, events::Event};

pub trait Widget {
    fn draw(&self, framebuffer: &mut crate::framebuffer::Framebuffer);
    fn handle_event(&mut self, event: &Event) -> bool;
    fn rect(&self) -> Rect;
    fn set_rect(&mut self, rect: Rect);
}

pub struct Button {
    rect: Rect,
    text: alloc::string::String,
    background_color: Color,
    text_color: Color,
    pressed: bool,
}

impl Button {
    pub fn new(rect: Rect, text: &str) -> Self {
        Button {
            rect,
            text: alloc::string::String::from(text),
            background_color: Color::GRAY,
            text_color: Color::BLACK,
            pressed: false,
        }
    }
}

impl Widget for Button {
    fn draw(&self, framebuffer: &mut crate::framebuffer::Framebuffer) {
        // Draw button background
        let color = if self.pressed {
            Color::rgb(150, 150, 150)
        } else {
            self.background_color
        };
        
        framebuffer.draw_rect(self.rect, color);
        
        // TODO: Draw text when font rendering is implemented
    }

    fn handle_event(&mut self, event: &Event) -> bool {
        match event {
            Event::MouseButton { button: crate::events::MouseButton::Left, pressed, position } => {
                if self.rect.x <= position.x && position.x < self.rect.x + self.rect.width as i32 &&
                   self.rect.y <= position.y && position.y < self.rect.y + self.rect.height as i32 {
                    self.pressed = *pressed;
                    return true;
                }
            }
            _ => {}
        }
        false
    }

    fn rect(&self) -> Rect {
        self.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }
}

pub struct Label {
    rect: Rect,
    text: alloc::string::String,
    text_color: Color,
}

impl Label {
    pub fn new(rect: Rect, text: &str) -> Self {
        Label {
            rect,
            text: alloc::string::String::from(text),
            text_color: Color::BLACK,
        }
    }
}

impl Widget for Label {
    fn draw(&self, _framebuffer: &mut crate::framebuffer::Framebuffer) {
        // TODO: Draw text when font rendering is implemented
    }

    fn handle_event(&mut self, _event: &Event) -> bool {
        false // Labels don't handle events
    }

    fn rect(&self) -> Rect {
        self.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }
}
