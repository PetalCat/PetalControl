use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::sleep;
use uc_core::{Point, InputEvent};
use uc_platform::{InputCapture, InputInjection, WindowsCapture, WindowsInjection};
use tracing::{info, debug};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ControlState {
    Local,
    Remote,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PeerPosition {
    Left,
    Right,
    None
}

pub struct InputCoordinator {
    state: Arc<Mutex<ControlState>>,
    peer_position: Arc<Mutex<PeerPosition>>,
    capture: Arc<Mutex<WindowsCapture>>,
    screen_size: (u32, u32),
}

impl InputCoordinator {
    pub fn new() -> anyhow::Result<Self> {
        let capture = WindowsCapture::new()?;
        let screen_size = capture.get_screen_size()?;
        
        Ok(Self {
            state: Arc::new(Mutex::new(ControlState::Local)),
            peer_position: Arc::new(Mutex::new(PeerPosition::None)), // Default off
            capture: Arc::new(Mutex::new(capture)),
            screen_size,
        })
    }

    pub fn set_peer_position(&self, pos: PeerPosition) {
        *self.peer_position.lock().unwrap() = pos;
    }

    pub fn get_state(&self) -> ControlState {
        *self.state.lock().unwrap()
    }

    pub async fn start_edge_detection(&self) {
        let capture = self.capture.clone();
        let state = self.state.clone();
        let peer_pos = self.peer_position.clone();
        let (width, height) = self.screen_size;

        info!("Starting edge detection. Screen: {}x{}", width, height);

        loop {
            // only check every 50ms to save CPU
            sleep(Duration::from_millis(50)).await;

            // 1. Get State
            let current_state = *state.lock().unwrap();
            
            // 2. If already remote, we let the input-streaming loop handle things 
            // (Note: we need a way to come BACK from remote. That's bidirectional. 
            // For Phase 2, we just want to Go Remote. Coming back requires the Peer to implement Edge Detection too).
            if current_state == ControlState::Remote {
                continue; 
            }

            // 3. Check Cursor
            let pos = {
                let cap = capture.lock().unwrap();
                cap.get_cursor_position().unwrap_or(Point { x: 0, y: 0 })
            };

            let pos_config = *peer_pos.lock().unwrap();

            let should_switch = match pos_config {
                PeerPosition::Left => pos.x <= 0,
                PeerPosition::Right => pos.x >= (width as i32 - 1),
                PeerPosition::None => false,
            };

            if should_switch {
                info!("Edge Hit! Switching to Remote.");
                *state.lock().unwrap() = ControlState::Remote;
                
                // TODO: Trigger the functionality to:
                // 1. Stop local input injection? (Actually we are capturing local input, we need to Suppress it locally and Send it).
                // Phase 2 MVP: We just start Sending. Windows behavior might be tricky (cursor hits wall). 
                // We might need to "Capture and Swallow" input.
                // For now, let's just update the State and let the UI/Logs prove we detected it.
            }
        }
    }
}
