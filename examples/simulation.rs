// Simple simulation: print a beat every two seconds, five times.
// (This used to be the crate binary, built on tokio; the library itself
// never needed an async runtime.)

use std::thread;
use std::time::Duration;

fn main() {
    println!("Starting hartbeat simulation...");

    for beat_count in 1..=5 {
        thread::sleep(Duration::from_secs(2));
        println!("Hartbeat #{} - System is alive!", beat_count);
    }

    println!("Hartbeat simulation complete.");
}
