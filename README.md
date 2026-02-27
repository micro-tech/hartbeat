# 🫀 Hartbeat

[![Crates.io](https://img.shields.io/crates/v/hartbeat.svg)](https://crates.io/crates/hartbeat)
[![Documentation](https://docs.rs/hartbeat/badge.svg)](https://docs.rs/hartbeat)
[![License](https://img.shields.io/crates/l/hartbeat.svg)](LICENSE)

A robust, configuration-driven heartbeat system for Rust applications, designed specifically for LLM/AI agents and distributed systems that need reliable health monitoring.

## 🌟 Features

- **📄 Markdown-Based Health Reports**: Emit and monitor system health via customizable Markdown files
- **⏰ Configurable Intervals**: Set heartbeat intervals via TOML configuration
- **🌍 Timezone Support**: Adjust timestamps to any timezone using `chrono`
- **🔌 Callback Integration**: Hook into heartbeat emissions for A2A (Agent-to-Agent) communication
- **🛡️ Graceful Shutdown**: Clean shutdown mechanism using atomic operations
- **🚀 Async & Sync Support**: Works with both threaded and async runtimes
- **📊 LLM/Agent Ready**: Designed for AI agents needing health monitoring and status reporting
- **🔧 Zero Configuration Start**: Works out of the box with sensible defaults

## 📦 Installation

Add `hartbeat` to your `Cargo.toml`:

```toml
[dependencies]
hartbeat = "0.1"
tokio = { version = "1", features = ["full"] }
log = "0.4"
```

## 🚀 Quick Start

### Basic Usage

```rust
use hartbeat::Hartbeat;
use std::thread;
use std::time::Duration;

fn main() {
    // Initialize logger
    env_logger::init();

    // Create hartbeat from config file
    let mut hb = Hartbeat::from_config("config.toml")
        .expect("Failed to load config");

    // Start emitting heartbeats
    hb.start();

    // Your application logic here
    thread::sleep(Duration::from_secs(60));

    // Graceful shutdown
    hb.stop();
}
```

### Configuration File (`config.toml`)

```toml
[heartbeat]
name = "My LLM Agent"
md_path = "heartbeat.md"
interval_secs = 30
timezone = "UTC"
```

### With Callback for Agent-to-Agent Communication

```rust
use hartbeat::Hartbeat;
use std::sync::Arc;

fn main() {
    let mut hb = Hartbeat::new(
        "Agent-1".to_string(),
        "status.md".to_string(),
        10,
        "EST".to_string()
    );

    // Set callback for A2A integration
    hb.set_callback(|content, timestamp, timezone| {
        println!("📨 Heartbeat received at {} ({})", timestamp, timezone);
        println!("Content: {}", content);
        
        // Send to other agents, log to system, etc.
    });

    hb.start();

    // Keep running...
    std::thread::sleep(std::time::Duration::from_secs(30));
    hb.stop();
}
```

## 📖 Use Cases

### LLM/AI Agent Monitoring

Perfect for monitoring the health of AI agents in production:

```rust
// Monitor your LLM agent's status
let mut agent_heartbeat = Hartbeat::new(
    "GPT-Agent-Alpha".to_string(),
    "agent_status.md".to_string(),
    15,
    "UTC".to_string()
);

agent_heartbeat.set_callback(|content, ts, tz| {
    // Report to monitoring dashboard
    send_to_monitoring_service(content, ts);
});

agent_heartbeat.start();
```

### Distributed System Health Checks

Monitor microservices and distributed components:

```rust
// Each service reports its heartbeat
let service_hb = Hartbeat::from_config("service_config.toml")?;
service_hb.start();

// Health status automatically emitted at configured intervals
```

### Network Resilience

Built with Starlink and unreliable networks in mind - includes automatic retry logic and timeout handling:

```rust
// Hartbeat continues even with network drops
// Automatically retries failed emissions
let resilient_hb = Hartbeat::new(
    "Remote-Agent".to_string(),
    "heartbeat.md".to_string(),
    30,
    "PST".to_string()
);
```

## 🔧 API Overview

### `Hartbeat::new()`

Create a new hartbeat instance:

```rust
pub fn new(
    name: String,
    md_path: String,
    interval_secs: u64,
    timezone: String
) -> Self
```

### `Hartbeat::from_config()`

Load configuration from TOML file:

```rust
pub fn from_config(config_path: &str) -> Result<Self, Box<dyn Error>>
```

### `set_callback()`

Register a callback for heartbeat emissions:

```rust
pub fn set_callback(&mut self, cb: impl Fn(&str, u64, &str) + Send + Sync + 'static)
```

Callback receives:
- `&str` - Markdown content from the heartbeat file
- `u64` - Unix timestamp (adjusted for timezone)
- `&str` - Timezone string

### `start()`

Begin emitting heartbeats:

```rust
pub fn start(&self)
```

### `stop()`

Gracefully stop the heartbeat thread:

```rust
pub fn stop(&self)
```

## 🛠️ Configuration Options

| Field | Type | Description | Default |
|-------|------|-------------|---------|
| `name` | String | Identifier for this heartbeat instance | Required |
| `md_path` | String | Path to markdown file to read/emit | Required |
| `interval_secs` | u64 | Seconds between heartbeat emissions | Required |
| `timezone` | String | Timezone for timestamp adjustment (e.g., "UTC", "EST") | "UTC" |
| `callback` | String (optional) | Future: URL or identifier for A2A callback | None |

## 📊 Markdown File Format

Your heartbeat markdown file can contain any status information:

```markdown
# Agent Status Report

- **Status**: Operational
- **Last Task**: Document processing
- **Memory Usage**: 45%
- **Active Connections**: 3

## Current Tasks
- Processing batch job #1234
- Monitoring system health
- Awaiting next instruction
```

The entire content is read and emitted with each heartbeat.

## 🌐 Timezone Support

Hartbeat uses `chrono` for timezone handling:

```rust
// Use standard timezone offsets
Hartbeat::new("Agent".into(), "status.md".into(), 30, "+05:00".into());

// Or common abbreviations
Hartbeat::new("Agent".into(), "status.md".into(), 30, "UTC".into());
```

## 🔍 Logging

Hartbeat uses the `log` crate for structured logging. Initialize your preferred logger:

```rust
// Using env_logger
env_logger::init();

// Using simple_logger
simple_logger::init().unwrap();

// Using tracing
tracing_subscriber::fmt::init();
```

## 🤝 Contributing

Contributions are welcome! This project follows Rust 2024 best practices.

### Development Setup

```bash
git clone https://github.com/microtech/hartbeat
cd hartbeat
cargo build
cargo test
cargo clippy
```

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 👤 Author

**John McConnell**
- Email: john.microtech@gmail.com
- GitHub: [@microtech](https://github.com/microtech)

## ☕ Support

If you find this project helpful, consider buying me a coffee!

[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20A%20Coffee-Donate-yellow.svg)](https://buymeacoffee.com/micro.tech)

## 🏷️ Keywords

- heartbeat
- health-check
- monitoring
- llm
- ai-agent
- agent-to-agent
- distributed-systems
- async
- tokio
- rust-2024

## 📚 Examples

Check out the `examples/` directory for more usage examples:

```bash
cargo run --example demo
```

## 🔮 Roadmap

- [ ] Built-in HTTP/REST callback support
- [ ] WebSocket streaming for real-time monitoring
- [ ] Prometheus metrics integration
- [ ] Custom serialization formats (JSON, YAML)
- [ ] Health check aggregation for multiple instances
- [ ] Dashboard UI for visualization

## 🐛 Known Issues

- Timezone parsing is basic - uses `chrono::FixedOffset`
- Callback URL configuration not yet implemented
- Limited error recovery for missing markdown files

## 🙏 Acknowledgments

Built for the AI agent and LLM community, designed to work reliably even on unreliable networks (like Starlink).

---

**Note**: This project is in active development. API may change before 1.0 release.