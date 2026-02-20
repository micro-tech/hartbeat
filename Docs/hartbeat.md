# Hartbeat for LLM/Agents

A lightweight Rust crate providing **heartbeat functionality** for LLM/Agents. Emits periodic health signals on startup and at configurable intervals to monitor agent liveness, status, and metrics.

## 🚀 Quick Start

### Installation
```toml
[dependencies]
heartbeat-llm = "0.1.0"  # Replace with actual crate name/version
tokio = { version = "1.0", features = ["full"] }
serde_json = "1.0"
```

### Basic Usage
```rust
use heartbeat_llm::{Hartbeat, HartbeatConfig};
use std::time::Duration;
use tokio;

#[tokio::main]
async fn main() {
    // Your LLM/Agent initialization here

    let config = HartbeatConfig::builder()
        .interval(Duration::from_secs(30))
        .agent_id("my-llm-agent")
        .build();

    let mut heartbeat = Hartbeat::new(config);
    
    // Emit startup heartbeat
    heartbeat.emit_startup().await;
    
    // Run periodic heartbeats (non-blocking)
    let handle = heartbeat.start_periodic();
    
    // Your main agent loop here...
    tokio::time::sleep(Duration::from_secs(300)).await;
    
    // Stop and emit shutdown heartbeat
    handle.abort();
    heartbeat.emit_shutdown().await;
}
```

## 📋 Features

- **Startup Signal**: Automatic heartbeat on agent initialization
- **Periodic Emission**: Runs at fixed intervals (e.g., 30s, 1m, 5m)
- **Rich Payloads**: Include timestamp, uptime, memory usage, task count, errors, custom metrics
- **Async & Non-Blocking**: Built with Tokio for high-performance agents
- **Multiple Outputs**: Console, file, HTTP endpoint, Kafka, etc. (extensible)
- **Graceful Shutdown**: Final heartbeat on exit
- **Zero Dependencies** (minimal): Only `tokio` and `serde` required

## 🔧 Configuration

```rust
let config = HartbeatConfig::builder()
    .interval(Duration::from_secs(30))      // Hartbeat every 30s
    .agent_id("llm-agent-42")              // Unique ID
    .include_metrics(true)                 // CPU/Mem usage
    .output(HartbeatOutput::Console)      // Or File, Http, etc.
    .payload_fn(|stats| {                  // Custom payload
        json!({
            "status": "healthy",
            "custom": stats
        })
    })
    .build();
```

### Default Payload Example
```json
{
  "timestamp": "2024-04-10T12:34:56Z",
  "agent_id": "llm-agent-42",
  "status": "healthy",
  "uptime_secs": 1234,
  "memory_mb": 256,
  "active_threads": 5,
  "last_error": null,
  "custom_metrics": {}
}
```

## 🎛️ Outputs

| Output | Description |
|--------|-------------|
| `Console` | Pretty-printed to stdout/stderr |
| `File(path)` | Append to log file |
| `Http(url)` | POST JSON to endpoint |
| `Custom(fn)` | User-defined serializer/sender |

## 🛠️ Advanced Usage

### Custom Metrics Collector
```rust
use heartbeat_llm::MetricsCollector;

let collector = MetricsCollector::default()
    .with_memory()
    .with_cpu()
    .with_custom(|| user_metric());

config.collector(collector);
```

### Error Handling
Hartbeats are fire-and-forget. Failed emissions are logged but don't crash the agent.

## 📊 Example Output

```
[2024-04-10 12:34:56] ❤️ HEARTBEAT (my-llm-agent)
Status: healthy | Uptime: 2m 14s | Mem: 128MB | Tasks: 3
```

## 🤝 Contributing

1. Fork & clone
2. `cargo test`
3. Submit PR

## 📄 License

MIT License - see [LICENSE](LICENSE) file.

---
*Keep your LLM/Agents alive and observable! 💓*
