use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufReader};
use uc_core::{InputEvent, Packet, Result};
use uc_platform::{InputCapture, InputInjection, WindowsInjection}; // Using Windows injection for now
use tracing::{info, error};
use std::sync::Arc;

/// Run the server (Receiver)
/// Listens on the specified port and injects received input events.
pub async fn run_server(port: u16) -> Result<()> {
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    info!("Listening on 0.0.0.0:{}", port);

    // Initialize injection (platform specific)
    // In a real app we'd make this generic or use a factory
    let injector = Arc::new(WindowsInjection::new()?);

    loop {
        let (mut socket, addr) = listener.accept().await?;
        info!("Accepted connection from: {}", addr);

        let injector = injector.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_connection(&mut socket, injector).await {
                error!("Connection error: {}", e);
            }
            info!("Connection closed: {}", addr);
        });
    }
}

/// Handle a single connection (Receiver logic)
async fn handle_connection(socket: &mut TcpStream, injector: Arc<WindowsInjection>) -> Result<()> {
    let mut reader = BufReader::new(socket);
    
    // Loop to read 4-byte length prefix + JSON payload
    loop {
        // Read length prefix
        let mut len_buf = [0u8; 4];
        if reader.read_exact(&mut len_buf).await.is_err() {
            // End of stream
            return Ok(());
        }
        let len = u32::from_le_bytes(len_buf) as usize;

        // Read payload
        let mut buffer = vec![0u8; len];
        reader.read_exact(&mut buffer).await?;

        // Deserialize
        let packet: Packet = serde_json::from_slice(&buffer).map_err(|e| uc_core::UcError::unknown(e.to_string()))?;

        // Inject event
        match packet.event {
            InputEvent::Mouse(mouse_event) => {
                use uc_core::MouseEvent;
                match mouse_event {
                    MouseEvent::Move { point } => injector.inject_mouse_move(point)?,
                    MouseEvent::Press { button, point } => injector.inject_mouse_press(button, point)?,
                    MouseEvent::Release { button, point } => injector.inject_mouse_release(button, point)?,
                    MouseEvent::Scroll { .. } => {}, // TODO: Implement scroll
                }
            }
            InputEvent::Keyboard(key_event) => {
                use uc_core::KeyEvent;
                match key_event {
                    KeyEvent::Press { key } => injector.inject_key_press(key)?,
                    KeyEvent::Release { key } => injector.inject_key_release(key)?,
                }
            }
        }
    }
}

/// Run the client (Sender)
/// Connects to the specified address and streams captured input events.
pub async fn run_client(address: String) -> Result<()> {
    // Connect to server
    info!("Connecting to {}...", address);
    let mut stream = TcpStream::connect(&address).await?;
    info!("Connected!");

    // Set up local capture
    let mut capture = uc_platform::WindowsCapture::new()?;
    capture.start()?;

    info!("Starting input stream... (Press Ctrl+C to stop)");

    // We need to continuously poll the capture and send events
    // Since Windows capture is currently synchronous/blocking (polling),
    // we'll run it in a separate blocking task or just loop with short sleeps for MVP.
    // Ideally we'd have an async stream of events.
    
    loop {
        // Poll for events (non-blocking call)
        if let Some(event) = capture.poll_event()? {
            // Serialize
            let packet = Packet::new(event);
            let json = serde_json::to_vec(&packet).map_err(|e| uc_core::UcError::unknown(e.to_string()))?;
            
            // Send length prefix + payload
            let len = json.len() as u32;
            stream.write_all(&len.to_le_bytes()).await?;
            stream.write_all(&json).await?;
        } else {
            // No event, yield briefly to avoid 100% CPU
            // In Phase 2 we'll use proper OS hooks/callbacks
            tokio::time::sleep(tokio::time::Duration::from_millis(15)).await;
        }
    }
}
