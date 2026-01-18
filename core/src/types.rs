//! Platform-agnostic input event types

use serde::{Deserialize, Serialize};

/// 2D coordinate point
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Mouse button
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

/// Mouse event types
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum MouseEvent {
    /// Cursor moved to absolute position
    Move { point: Point },
    /// Mouse button pressed
    Press { button: MouseButton, point: Point },
    /// Mouse button released
    Release { button: MouseButton, point: Point },
    /// Mouse wheel scrolled
    Scroll { delta_x: i32, delta_y: i32, point: Point },
}

/// Virtual key codes (subset for Phase 0)
/// We'll expand this in Phase 4 when we add full keyboard support
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VirtualKey {
    // Control keys
    Enter,
    Escape,
    Backspace,
    Tab,
    Space,
    
    // Modifiers
    Shift,
    Control,
    Alt,
    Meta, // Windows key / Command key
    
    // Placeholder for other keys (will expand later)
    Char(char),
}

/// Keyboard event types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyEvent {
    Press { key: VirtualKey },
    Release { key: VirtualKey },
}

/// Input event - the main event type
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum InputEvent {
    Mouse(MouseEvent),
    Keyboard(KeyEvent),
}

impl InputEvent {
    pub fn mouse_move(x: i32, y: i32) -> Self {
        Self::Mouse(MouseEvent::Move {
            point: Point::new(x, y),
        })
    }

    pub fn mouse_press(button: MouseButton, x: i32, y: i32) -> Self {
        Self::Mouse(MouseEvent::Press {
            button,
            point: Point::new(x, y),
        })
    }

    pub fn mouse_release(button: MouseButton, x: i32, y: i32) -> Self {
        Self::Mouse(MouseEvent::Release {
            button,
            point: Point::new(x, y),
        })
    }

    pub fn key_press(key: VirtualKey) -> Self {
        Self::Keyboard(KeyEvent::Press { key })
    }

    pub fn key_release(key: VirtualKey) -> Self {
        Self::Keyboard(KeyEvent::Release { key })
    }
}
