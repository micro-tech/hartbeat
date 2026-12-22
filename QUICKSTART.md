# 🚀 Hartbeat Quick Start Guide

Get up and running with Hartbeat in under 5 minutes!

## Installation

Add Hartbeat to your `Cargo.toml`:

```toml
[dependencies]
hartbeat = "0.2"
log = "0.4"
env_logger = "0.11"
```

## Your First Heartbeat

### Step 1: Create a Configuration File

Create `config.toml` in your project root:

```toml
[heartbeat]
name = "My First Agent"
md_path = "heartbeat.md"
interval_secs = 10
timezone = "UTC"
```

### Step 2: Create a Status File

Create `heartbeat.md` in your project root:

```markdown
# System Status

**Status:** ✅ Operational
**Agent:** My First Agent

## Health Metrics
- CPU: Normal
- Memory: Healthy
- Network: Connected
```

### Step 3: Write Your Code

Create `src/main.rs`:

```rust
use hartbeat::Hartbeat;
use std::thread;
use std::time::Duration;

fn main() {
    // Initialize logging
    env_logger::init();

    // Load hartbeat from config
    let hb = Hartbeat::from_config("config.toml")
        .expect("Failed to load config");

    // Start emitting heartbeats
    hb.start();
    
    println!("Heartbeat started! Press Ctrl+C to stop.");

    // Your application logic here
    loop {
        thread::sleep(Duration::from_secs(1));
        // Do your work...
    }
}
```

### Step 4: Run It!

```bash
RUST_LOG=info cargo run
```

You should see heartbeat messages every 10 seconds! 🎉

## Next Steps

### Adding a Callback

Want to do something when a heartbeat fires? Add a callback:

```rust
let mut hb = Hartbeat::from_config("config.toml")?;

hb.set_callback(|content, timestamp, timezone| {
    println!("💓 Heartbeat at {}", timestamp);
    
    // Send to monitoring service
    // Log to database
    // Notify other agents
    // etc.
});

hb.start();
```

### Manual Configuration

Don't want a config file? Create it in code:

```rust
let hb = Hartbeat::new(
    "My Agent".to_string(),
    "status.md".to_string(),
    30,  // 30 seconds interval
    "EST".to_string(),
);
```

### Graceful Shutdown

Stop the heartbeat cleanly:

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use signal_hook::consts::SIGINT;
use signal_hook::iterator::Signals;

fn main() {
    let hb = Hartbeat::from_config("config.toml").unwrap();
    hb.start();
    
    // Setup signal handler
    let mut signals = Signals::new(&[SIGINT]).unwrap();
    
    // Wait for Ctrl+C
    for _ in signals.forever() {
        println!("\nShutting down gracefully...");
        hb.stop();
        break;
    }
}
```

### Timezone Examples

```rust
// UTC
Hartbeat::new(..., "UTC".to_string());

// US Eastern (fixed offset)
Hartbeat::new(..., "-05:00".to_string());

// Custom offset
Hartbeat::new(..., "-08:00".to_string());
```

## Common Use Cases

### LLM Agent Monitoring

```rust
// Monitor your AI agent's health
let mut agent_hb = Hartbeat::new(
    "GPT-Agent-v1".into(),
    "agent_status.md".into(),
    15,
    "UTC".into(),
);

agent_hb.set_callback(|content, ts, _| {
    // Parse content and send to monitoring
    if content.contains("ERROR") {
        alert_ops_team(ts);
    }
});
```

### Microservice Health Check

```rust
// Each service reports its health
let service_hb = Hartbeat::from_config("service.toml")?;
service_hb.start();

// Update status file as needed
std::fs::write("heartbeat.md", format!(
    "# Service Health\nRequests: {}\nErrors: {}",
    request_count, error_count
))?;
```

### Distributed System Coordination

```rust
// Agent-to-agent communication
let mut a2a_hb = Hartbeat::new(...);

a2a_hb.set_callback(|content, ts, tz| {
    // Broadcast to other agents
    broadcast_to_swarm(content, ts);
    
    // Update shared state
    update_consensus(content);
});
```

## Examples

Run the included examples:

```bash
# Basic demo
cargo run --example demo

# With logging
RUST_LOG=info cargo run --example demo
```

## Troubleshooting

### "No such file or directory" error

Make sure `heartbeat.md` exists:

```bash
touch heartbeat.md
echo "# Status: OK" > heartbeat.md
```

### Heartbeats not appearing

Enable logging to see what's happening:

```bash
RUST_LOG=hartbeat=info cargo run
```

### Invalid timezone error

Abbreviations and offsets both work (fixed offsets, no DST switching):
- ✅ `"UTC"`, `"EST"`, `"EDT"`, `"PST"`
- ✅ `"+05:00"`
- ✅ `"-08:00"`

## Configuration Tips

### Development
```toml
interval_secs = 5  # Fast heartbeats for testing
```

### Production
```toml
interval_secs = 60  # Less frequent for production
```

### Debugging
```toml
interval_secs = 1  # Very fast for debugging
```

## What's Next?

- Read the [full documentation](https://docs.rs/hartbeat)
- Check out the [README.md](README.md) for advanced features
- Review [examples/](examples/) for more code samples
- Read the [API documentation](https://docs.rs/hartbeat)

## Need Help?

- 📖 [Full Documentation](https://docs.rs/hartbeat)
- 🐛 [Report Issues](https://github.com/micro-tech/hartbeat/issues)
- 💬 [Discussions](https://github.com/micro-tech/hartbeat/discussions)

---

**Happy Heartbeating!** 💓