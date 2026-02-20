```toml
[dependencies]
heartbeat = { path = "." }
tokio = { version = "1", features = ["full"] }
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

```rust
use heartbeat::Hartbeat;
use std::time::Duration;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let mut hb = Hartbeat::new("Demo LLM Agent".to_string(), Duration::from_secs(5));
    hb.start().await;

    // Simulate agent running
    tokio::time::sleep(Duration::from_secs(30)).await;

    hb.stop().await;
}
```
