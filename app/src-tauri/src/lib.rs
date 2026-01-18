use tauri::{State, Manager};
use std::sync::{Arc, Mutex};
use uc_core::InputEvent;
use uc_platform::{InputCapture, InputInjection, WindowsCapture, WindowsInjection};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader};
use tracing::{info, error};

mod coordinator;
use coordinator::{InputCoordinator, PeerPosition, ControlState};

// Shared state to manage connection status
struct AppState {
    server_status: Mutex<String>,
    peer_status: Mutex<String>,
    coordinator: Arc<InputCoordinator>,
}

#[tauri::command]
async fn get_status(state: State<'_, AppState>) -> std::result::Result<(String, String), String> {
    let server = state.server_status.lock().unwrap().clone();
    let peer = state.peer_status.lock().unwrap().clone();
    Ok((server, peer))
}

#[tauri::command]
async fn set_peer_layout(layout: String, state: State<'_, AppState>) -> std::result::Result<(), String> {
    let pos = match layout.as_str() {
        "Left" => PeerPosition::Left,
        "Right" => PeerPosition::Right,
        "None" => PeerPosition::None,
        _ => return Err("Invalid layout".into()),
    };
    state.coordinator.set_peer_position(pos);
    Ok(())
}

#[tauri::command]
async fn connect_peer(address: String, state: State<'_, AppState>) -> std::result::Result<String, String> {
    // Update status
    {
        let mut status = state.peer_status.lock().unwrap();
        *status = format!("Connecting to {}", address);
    }
    
    let addr_clone = address.clone();
    let coord = state.coordinator.clone();

    // Spawn client task
    tauri::async_runtime::spawn(async move {
        if let Err(e) = run_client_internal(addr_clone, coord).await {
            error!("Client error: {}", e);
        }
    });

    Ok(format!("Connected to {}", address))
}

// Internal helper to start server (called on app setup)
fn spawn_server(port: u16, state: &AppState) {
    {
        let mut status = state.server_status.lock().unwrap();
        *status = format!("Listening on port {}", port);
    }
    
    tauri::async_runtime::spawn(async move {
        if let Err(e) = run_server_internal(port).await {
            error!("Server error: {}", e);
        }
    });
}

// Internal helper to start coordinator
fn spawn_coordinator(coord: Arc<InputCoordinator>) {
    tauri::async_runtime::spawn(async move {
        coord.start_edge_detection().await;
    });
}

// ... run_server_internal remains unchanged ...
// Internal Server Logic (Copy of agent/network.rs logic adapted for Tauri)
async fn run_server_internal(port: u16) -> uc_core::Result<()> {
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    info!("Server listening on port {}", port);

    // Initialize injection
    let injector = Arc::new(WindowsInjection::new()?);

    loop {
        let (mut socket, addr) = listener.accept().await?;
        info!("Accepted connection from: {}", addr);
        
        let injector = injector.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(socket);
            loop {
                let mut len_buf = [0u8; 4];
                if reader.read_exact(&mut len_buf).await.is_err() { break; }
                let len = u32::from_le_bytes(len_buf) as usize;
                let mut buffer = vec![0u8; len];
                if reader.read_exact(&mut buffer).await.is_err() { break; }
                
                if let Ok(packet) = serde_json::from_slice::<uc_core::Packet>(&buffer) {
                    match packet.event {
                        InputEvent::Mouse(m) => {
                            use uc_core::MouseEvent::*;
                            match m {
                                Move { point } => { let _ = injector.inject_mouse_move(point); }
                                Press { button, point } => { let _ = injector.inject_mouse_press(button, point); }
                                Release { button, point } => { let _ = injector.inject_mouse_release(button, point); }
                                _ => {}
                            }
                        }
                        InputEvent::Keyboard(k) => {
                            use uc_core::KeyEvent::*;
                            match k {
                                Press { key } => { let _ = injector.inject_key_press(key); }
                                Release { key } => { let _ = injector.inject_key_release(key); }
                            }
                        }
                    }
                }
            }
        });
    }
}

// Internal Client Logic
async fn run_client_internal(address: String, coord: Arc<InputCoordinator>) -> uc_core::Result<()> {
    let mut stream = TcpStream::connect(&address).await?;
    let mut capture = WindowsCapture::new()?;
    capture.start()?;

    loop {
        // GATING LOGIC: Check if we are in Remote state
        let is_remote = coord.get_state() == ControlState::Remote;

        if is_remote {
            if let Some(event) = capture.poll_event()? {
                let packet = uc_core::Packet::new(event);
                let json = serde_json::to_vec(&packet).map_err(|e| uc_core::UcError::unknown(e.to_string()))?;
                let len = json.len() as u32;
                stream.write_all(&len.to_le_bytes()).await?;
                stream.write_all(&json).await?;
            } else {
                tokio::time::sleep(tokio::time::Duration::from_millis(5)).await; // Faster polling when active
            }
        } else {
            tokio::time::sleep(tokio::time::Duration::from_millis(20)).await; // Slower polling when idle
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new().build())
        .setup(|app| {
            let coordinator = match InputCoordinator::new() {
                Ok(c) => Arc::new(c),
                Err(e) => {
                    error!("Failed to init coordinator: {}", e);
                    return Err(Box::new(std::io::Error::new(std::io::ErrorKind::Other, e)));
                }
            };
            
            let state = AppState { 
                server_status: Mutex::new("Initializing...".to_string()),
                peer_status: Mutex::new("Idle".to_string()),
                coordinator: coordinator.clone(),
            };
            
            // Auto-start server on port 8000
            spawn_server(8000, &state);

            // Start Edge Detection
            spawn_coordinator(coordinator);

            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_status, connect_peer, set_peer_layout])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
