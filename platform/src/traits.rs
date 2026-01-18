//! Platform abstraction traits

use uc_core::{InputEvent, MouseButton, Point, Result, VirtualKey};

/// Input capture trait - captures system-wide input events
pub trait InputCapture {
    /// Start capturing input events
    fn start(&mut self) -> Result<()>;

    /// Poll for the next input event (non-blocking)
    /// Returns None if no events are available
    fn poll_event(&mut self) -> Result<Option<InputEvent>>;

    /// Get current cursor position
    fn get_cursor_position(&self) -> Result<Point>;

    /// Get primary screen resolution (width, height)
    fn get_screen_size(&self) -> Result<(u32, u32)>;

    /// Stop capturing input events
    fn stop(&mut self) -> Result<()>;
}

/// Input injection trait - injects synthetic input events
pub trait InputInjection {
    /// Move the mouse cursor to an absolute position
    fn inject_mouse_move(&self, point: Point) -> Result<()>;

    /// Inject a mouse button press
    fn inject_mouse_press(&self, button: MouseButton, point: Point) -> Result<()>;

    /// Inject a mouse button release
    fn inject_mouse_release(&self, button: MouseButton, point: Point) -> Result<()>;

    /// Inject a key press
    fn inject_key_press(&self, key: VirtualKey) -> Result<()>;

    /// Inject a key release
    fn inject_key_release(&self, key: VirtualKey) -> Result<()>;

    /// Warp cursor to position (instant teleport, no interpolation)
    fn warp_cursor(&self, point: Point) -> Result<()> {
        self.inject_mouse_move(point)
    }
}
