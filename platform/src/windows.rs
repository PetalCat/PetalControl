//! Windows platform implementation using Win32 APIs

use uc_core::{InputEvent, MouseButton, Point, Result, UcError, VirtualKey};
use crate::traits::{InputCapture, InputInjection};
use windows_sys::Win32::{
    Foundation::POINT,
    UI::Input::KeyboardAndMouse::*,
    UI::WindowsAndMessaging::*,
};
use std::sync::{Arc, Mutex};
use std::collections::VecDeque;

/// Windows input capture using polling (Phase 0 simple approach)
/// In Phase 1+ we'll use hooks for proper capture
pub struct WindowsCapture {
    events: Arc<Mutex<VecDeque<InputEvent>>>,
    last_position: Point,
}

impl WindowsCapture {
    pub fn new() -> Result<Self> {
        Ok(Self {
            events: Arc::new(Mutex::new(VecDeque::new())),
            last_position: Point::new(0, 0),
        })
    }
}

impl InputCapture for WindowsCapture {
    fn start(&mut self) -> Result<()> {
        // Phase 0: Just polling, no hooks yet
        // We'll add proper event hooks in Phase 1
        Ok(())
    }

    fn poll_event(&mut self) -> Result<Option<InputEvent>> {
        // For Phase 0, we'll just track mouse movement via polling
        // This is enough to test the pipeline
        let current_pos = self.get_cursor_position()?;
        
        if current_pos != self.last_position {
            self.last_position = current_pos;
            return Ok(Some(InputEvent::mouse_move(current_pos.x, current_pos.y)));
        }

        // Check for mouse button states
        unsafe {
            if GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000 != 0 {
                return Ok(Some(InputEvent::mouse_press(
                    MouseButton::Left,
                    current_pos.x,
                    current_pos.y,
                )));
            }
            if GetAsyncKeyState(VK_RBUTTON as i32) as u16 & 0x8000 != 0 {
                return Ok(Some(InputEvent::mouse_press(
                    MouseButton::Right,
                    current_pos.x,
                    current_pos.y,
                )));
            }
        }

        Ok(None)
    }

    fn get_cursor_position(&self) -> Result<Point> {
        unsafe {
            let mut point = POINT { x: 0, y: 0 };
            if GetCursorPos(&mut point) == 0 {
                return Err(UcError::platform("Failed to get cursor position"));
            }
            Ok(Point::new(point.x, point.y))
        }
    }

    fn get_screen_size(&self) -> Result<(u32, u32)> {
        unsafe {
            let width = GetSystemMetrics(SM_CXSCREEN);
            let height = GetSystemMetrics(SM_CYSCREEN);
            
            if width == 0 || height == 0 {
                return Err(uc_core::UcError::Platform("Failed to get screen metrics".into()));
            }
            Ok((width as u32, height as u32))
        }
    }

    fn stop(&mut self) -> Result<()> {
        Ok(())
    }
}

/// Windows input injection using SendInput
pub struct WindowsInjection;

impl WindowsInjection {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }
}

impl InputInjection for WindowsInjection {
    fn inject_mouse_move(&self, point: Point) -> Result<()> {
        unsafe {
            // Get screen dimensions for normalization
            let screen_width = GetSystemMetrics(SM_CXSCREEN);
            let screen_height = GetSystemMetrics(SM_CYSCREEN);

            // Convert to normalized coordinates (0-65535)
            let normalized_x = ((point.x as f64 / screen_width as f64) * 65535.0) as i32;
            let normalized_y = ((point.y as f64 / screen_height as f64) * 65535.0) as i32;

            let mut input = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: normalized_x,
                        dy: normalized_y,
                        mouseData: 0,
                        dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };

            let result = SendInput(1, &mut input, std::mem::size_of::<INPUT>() as i32);
            if result == 0 {
                return Err(UcError::platform("Failed to inject mouse move"));
            }
        }

        Ok(())
    }

    fn inject_mouse_press(&self, button: MouseButton, point: Point) -> Result<()> {
        // Move to position first
        self.inject_mouse_move(point)?;

        let flag = match button {
            MouseButton::Left => MOUSEEVENTF_LEFTDOWN,
            MouseButton::Right => MOUSEEVENTF_RIGHTDOWN,
            MouseButton::Middle => MOUSEEVENTF_MIDDLEDOWN,
            MouseButton::X1 => MOUSEEVENTF_XDOWN,
            MouseButton::X2 => MOUSEEVENTF_XDOWN,
        };

        unsafe {
            let mut input = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: if matches!(button, MouseButton::X1) {
                            XBUTTON1 as u32
                        } else if matches!(button, MouseButton::X2) {
                            XBUTTON2 as u32
                        } else {
                            0
                        },
                        dwFlags: flag,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };

            let result = SendInput(1, &mut input, std::mem::size_of::<INPUT>() as i32);
            if result == 0 {
                return Err(UcError::platform("Failed to inject mouse press"));
            }
        }

        Ok(())
    }

    fn inject_mouse_release(&self, button: MouseButton, point: Point) -> Result<()> {
        let flag = match button {
            MouseButton::Left => MOUSEEVENTF_LEFTUP,
            MouseButton::Right => MOUSEEVENTF_RIGHTUP,
            MouseButton::Middle => MOUSEEVENTF_MIDDLEUP,
            MouseButton::X1 => MOUSEEVENTF_XUP,
            MouseButton::X2 => MOUSEEVENTF_XUP,
        };

        unsafe {
            let mut input = INPUT {
                r#type: INPUT_MOUSE,
                Anonymous: INPUT_0 {
                    mi: MOUSEINPUT {
                        dx: 0,
                        dy: 0,
                        mouseData: if matches!(button, MouseButton::X1) {
                            XBUTTON1 as u32
                        } else if matches!(button, MouseButton::X2) {
                            XBUTTON2 as u32
                        } else {
                            0
                        },
                        dwFlags: flag,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };

            let result = SendInput(1, &mut input, std::mem::size_of::<INPUT>() as i32);
            if result == 0 {
                return Err(UcError::platform("Failed to inject mouse release"));
            }
        }

        Ok(())
    }

    fn inject_key_press(&self, key: VirtualKey) -> Result<()> {
        let vk = virtual_key_to_windows(key)?;

        unsafe {
            let mut input = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        wScan: 0,
                        dwFlags: 0,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };

            let result = SendInput(1, &mut input, std::mem::size_of::<INPUT>() as i32);
            if result == 0 {
                return Err(UcError::platform("Failed to inject key press"));
            }
        }

        Ok(())
    }

    fn inject_key_release(&self, key: VirtualKey) -> Result<()> {
        let vk = virtual_key_to_windows(key)?;

        unsafe {
            let mut input = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        wScan: 0,
                        dwFlags: KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };

            let result = SendInput(1, &mut input, std::mem::size_of::<INPUT>() as i32);
            if result == 0 {
                return Err(UcError::platform("Failed to inject key release"));
            }
        }

        Ok(())
    }

    fn warp_cursor(&self, point: Point) -> Result<()> {
        unsafe {
            if SetCursorPos(point.x, point.y) == 0 {
                return Err(UcError::platform("Failed to warp cursor"));
            }
        }
        Ok(())
    }
}

/// Convert our VirtualKey to Windows VK_ constants
fn virtual_key_to_windows(key: VirtualKey) -> Result<u16> {
    let vk = match key {
        VirtualKey::Enter => VK_RETURN,
        VirtualKey::Escape => VK_ESCAPE,
        VirtualKey::Backspace => VK_BACK,
        VirtualKey::Tab => VK_TAB,
        VirtualKey::Space => VK_SPACE,
        VirtualKey::Shift => VK_SHIFT,
        VirtualKey::Control => VK_CONTROL,
        VirtualKey::Alt => VK_MENU,
        VirtualKey::Meta => VK_LWIN,
        VirtualKey::Char(c) => {
            // Convert character to virtual key code
            let upper = c.to_ascii_uppercase();
            if upper.is_ascii_alphanumeric() {
                upper as u16
            } else {
                return Err(UcError::not_supported(format!("Character '{}'", c)));
            }
        }
    };

    Ok(vk as u16)
}
