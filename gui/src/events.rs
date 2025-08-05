use crate::{Point, window::WindowId};
use alloc::collections::VecDeque;

#[derive(Debug, Clone)]
pub enum Event {
    MouseMove { position: Point },
    MouseButton { button: MouseButton, pressed: bool, position: Point },
    KeyPress { key: Key, pressed: bool },
    WindowClose { window_id: WindowId },
    WindowResize { window_id: WindowId, width: u32, height: u32 },
    WindowMove { window_id: WindowId, x: i32, y: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9,
    Space, Enter, Escape, Backspace, Tab,
    Up, Down, Left, Right,
    Unknown,
}

pub struct EventQueue {
    events: VecDeque<Event>,
}

impl EventQueue {
    pub fn new() -> Self {
        EventQueue {
            events: VecDeque::new(),
        }
    }

    pub fn push_event(&mut self, event: Event) {
        self.events.push_back(event);
    }

    pub fn pop_event(&mut self) -> Option<Event> {
        self.events.pop_front()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn clear(&mut self) {
        self.events.clear();
    }
}
