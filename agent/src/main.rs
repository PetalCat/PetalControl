use clap::{Parser, Subcommand};
use tracing::{info, error, Level};
use uc_core::Result;

mod network;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Start in server mode (Receiver) - Controlled by another machine
    Listen {
        #[arg(short, long, default_value_t = 8000)]
        port: u16,
    },
    /// Start in client mode (Sender) - Control another machine
    Connect {
        /// Address to connect to (e.g., 192.168.1.5:8000)
        address: String,
    },
    /// Run local capture test (Phase 0 legacy)
    TestCapture,
    /// Run local injection test (Phase 0 legacy)
    TestInject,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    let args = Args::parse();

    match args.command {
        Commands::Listen { port } => {
            info!("Starting server (Receiver) mode...");
            network::run_server(port).await?;
        }
        Commands::Connect { address } => {
            info!("Starting client (Sender) mode...");
            network::run_client(address).await?;
        }
        Commands::TestCapture => {
            // Legacy synchronous test
            run_test_capture();
        }
        Commands::TestInject => {
            // Legacy synchronous test
            run_test_inject();
        }
    }

    Ok(())
}

fn run_test_capture() {
    // Phase 0 capture test code moved here
    use uc_platform::{InputCapture, WindowsCapture};
    use std::{thread, time::Duration};

    info!("Testing input capture...");
    
    let mut capture = match WindowsCapture::new() {
        Ok(c) => c,
        Err(e) => {
            error!("Failed to create capture: {}", e);
            return;
        }
    };

    if let Err(e) = capture.start() {
        error!("Failed to start capture: {}", e);
        return;
    }

    let mut event_count = 0;
    // Run for 10 seconds then exit
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        match capture.poll_event() {
            Ok(Some(event)) => {
                info!("Event #{}: {:?}", event_count, event);
                event_count += 1;
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(e) => {
                error!("Error polling: {}", e);
                break;
            }
        }
    }
}

fn run_test_inject() {
    // Phase 0 inject test code moved here
    use uc_platform::{InputInjection, WindowsInjection};
    use uc_core::{Point, MouseButton};
    use std::{thread, time::Duration};

    let injection = match WindowsInjection::new() {
        Ok(i) => i,
        Err(e) => {
            error!("Failed to create injection: {}", e);
            return;
        }
    };
    
    thread::sleep(Duration::from_secs(2));

    let center_x = 500;
    let center_y = 500;
    let size = 200;

    let points = vec![
        Point::new(center_x - size, center_y - size),
        Point::new(center_x + size, center_y - size),
        Point::new(center_x + size, center_y + size),
        Point::new(center_x - size, center_y + size),
        Point::new(center_x - size, center_y - size),
    ];

    for point in points {
        let _ = injection.inject_mouse_move(point);
        thread::sleep(Duration::from_secs(1));
    }
    
    let center = Point::new(center_x, center_y);
    let _ = injection.inject_mouse_press(MouseButton::Left, center);
    thread::sleep(Duration::from_millis(100));
    let _ = injection.inject_mouse_release(MouseButton::Left, center);
}
