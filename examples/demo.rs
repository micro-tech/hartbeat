// Demo example for hartbeat library
// This example demonstrates how to use hartbeat with callbacks and configuration

use hartbeat::Hartbeat;

use std::thread;
use std::time::Duration;

fn main() {
    // Initialize logger to see hartbeat output
    env_logger::init();

    println!("Starting Hartbeat Demo...\n");

    // Example 1: Basic usage with manual configuration
    println!("=== Example 1: Basic Hartbeat ===");
    let hb1 = Hartbeat::new(
        "Demo Agent".to_string(),
        "heartbeat.md".to_string(),
        5,
        "UTC".to_string(),
    );

    hb1.start();
    thread::sleep(Duration::from_secs(12));
    hb1.stop();

    println!("\n=== Example 2: Hartbeat with Callback ===");

    // Example 2: Using callback for A2A communication
    let mut hb2 = Hartbeat::new(
        "Agent-With-Callback".to_string(),
        "heartbeat.md".to_string(),
        3,
        "EST".to_string(),
    );

    // Set up callback to handle heartbeat emissions
    hb2.set_callback(|content, timestamp, timezone| {
        println!("\n📨 Callback received:");
        println!("  Timestamp: {} ({})", timestamp, timezone);
        println!(
            "  Content preview: {}",
            &content.lines().next().unwrap_or("")
        );
        println!("  Content length: {} bytes", content.len());
    });

    hb2.start();
    thread::sleep(Duration::from_secs(10));
    hb2.stop();

    println!("\n=== Example 3: Loading from config.toml ===");

    // Example 3: Load from configuration file
    match Hartbeat::from_config("config.toml") {
        Ok(mut hb3) => {
            hb3.set_callback(|_content, ts, tz| {
                println!("\n💓 Config-based heartbeat at {} ({})", ts, tz);
            });

            hb3.start();
            thread::sleep(Duration::from_secs(8));
            hb3.stop();
        }
        Err(e) => {
            eprintln!("Failed to load config: {}", e);
        }
    }

    println!("\n=== Demo Complete ===");
}
