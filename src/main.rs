use tokio::time::{self, Duration};

#[tokio::main]
async fn main() {
    println!("Starting hartbeat simulation...");

    let mut interval = time::interval(Duration::from_secs(2));
    let mut beat_count = 0;
    let max_beats = 5;

    while beat_count < max_beats {
        interval.tick().await;
        beat_count += 1;
        println!("Hartbeat #{} - System is alive!", beat_count);
    }

    println!("Hartbeat simulation complete.");
}
