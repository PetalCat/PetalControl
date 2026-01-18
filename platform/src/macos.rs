//! macOS platform implementation (stub for now)
//! 
//! This will be implemented in a future phase when testing on macOS

use uc_core::{InputEvent, MouseButton, Point, Result, UcError, VirtualKey};
use crate::traits::{InputCapture, InputInjection};

pub struct MacOSCapture;
pub struct MacOSInjection;

impl MacOSCapture {
    pub fn new() -> Result<Self> {
        Err(UcError::not_supported(
            "macOS capture not yet implemented - Phase 0 focus is Windows",
        ))
    }
}

impl InputCapture for MacOSCapture {
    fn start(&mut self) -> Result<()> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }

    fn poll_event(&mut self) -> Result<Option<InputEvent>> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }

    fn get_cursor_position(&self) -> Result<Point> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }

    fn stop(&mut self) -> Result<()> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }
}

impl MacOSInjection {
    pub fn new() -> Result<Self> {
        Err(UcError::not_supported(
            "macOS injection not yet implemented - Phase 0 focus is Windows",
        ))
    }
}

impl InputInjection for MacOSInjection {
    fn inject_mouse_move(&self, _point: Point) -> Result<()> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }

    fn inject_mouse_press(&self, _button: MouseButton, _point: Point) -> Result<()> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }

    fn inject_mouse_release(&self, _button: MouseButton, _point: Point) -> Result<()> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }

    fn inject_key_press(&self, _key: VirtualKey) -> Result<()> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }

    fn inject_key_release(&self, _key: VirtualKey) -> Result<()> {
        Err(UcError::not_supported("macOS not yet implemented"))
    }
}
