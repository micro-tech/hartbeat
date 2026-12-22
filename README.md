# 🫀 Hartbeat

[![Crates.io](https://img.shields.io/crates/v/hartbeat.svg)](https://crates.io/crates/hartbeat)
[![Documentation](https://docs.rs/hartbeat/badge.svg)](https://docs.rs/hartbeat)
[![License](https://img.shields.io/crates/l/hartbeat.svg)](LICENSE)

A small Markdown-file heartbeat for Rust LLM/AI agents. On start and then
once per interval, hartbeat re-reads a Markdown status file and passes its
content to your callback (and the `log` crate). That is the whole crate: one
background thread, no async runtime, no network I/O.

## Features

- **Markdown status file**: whatever you write in the file is emitted each beat
- **Configurable interval** via code or a TOML config file
- **Callback integration** for agent-to-agent or monitoring hooks
- **Beat metadata** (0.2): tick count, uptime, and local time via `set_beat_callback`
- **Graceful shutdown**: `stop()` is noticed promptly; `start()` after `stop()` restarts cleanly

## Installation

```toml
[dependencies]
hartbeat = "0.2"
log = "0.4"
```

## Quick start

```rust
use hartbeat::Hartbeat;
use std::thread;
use std::time::Duration;

fn main() {
    env_logger::init();

    let mut hb = Hartbeat::from_config("config.toml")
        .expect("Failed to load config");

    hb.set_callback(|content, timestamp, timezone| {
        println!("heartbeat at {timestamp} ({timezone})");
        println!("{content}");
    });

    hb.start();
    thread::sleep(Duration::from_secs(60));
    hb.stop();
}
```

`config.toml` — flat or nested under `[heartbeat]`, both load:

```toml
[heartbeat]
name = "My LLM Agent"
md_path = "heartbeat.md"
interval_secs = 30
timezone = "UTC"
```

Or construct it in code:

```rust
let mut hb = Hartbeat::new(
    "Agent-1".to_string(),
    "status.md".to_string(),
    10,
    "EST".to_string(),
);
hb.start();
```

## Beat callback

The original callback receives `(content, timestamp, timezone)` where
`timestamp` is a Unix timestamp in UTC seconds (a Unix timestamp does not
change with timezone). For tick count, uptime, and the local time formatted
in the configured timezone, use the additive beat callback — both fire when
both are set, and either may be set before or after `start()`:

```rust
hb.set_beat_callback(|beat| {
    println!(
        "#{} at {} ({}) uptime {:?}",
        beat.tick, beat.local_time, beat.timezone, beat.uptime
    );
});
```

`hartbeat::is_heartbeat_missed(last_beat_unix, interval_secs, now_unix)`
reports whether more than three intervals have passed since the last beat —
handy for a watchdog watching someone else's heartbeat.

## Configuration

| Field | Type | Description | Default |
|-------|------|-------------|---------|
| `name` | String | Identifier for this heartbeat instance | Required |
| `md_path` | String | Path to Markdown file to read/emit | Required |
| `interval_secs` | u64 | Seconds between beats (clamped to at least 1) | Required |
| `timezone` | String | Timezone for the formatted local time | `"UTC"` |
| `callback` | String (optional) | Reserved, not interpreted | None |

## Timezones

Timezones are fixed offsets. Common abbreviations (`UTC`, `EST`, `EDT`,
`CST`, `CDT`, `MST`, `MDT`, `PST`, `PDT`, `AKST`, `AKDT`, `HST`, `BST`,
`CET`, `CEST`) and explicit offsets (`+05:00`, `-08:00`) are accepted.
There is no daylight-saving switching: `EST` is always UTC-5, so use `EDT`
(UTC-4) during daylight time if that is what you mean. Unrecognized strings
fall back to UTC with a warning.

## Lifecycle

- `start()` emits one beat immediately, then beats per interval on a
  background thread. Calling it while already running is a no-op.
- `stop()` signals the thread, which notices within ~50ms regardless of
  the interval.
- `start()` after `stop()` begins a fresh run with tick and uptime reset.
- If the Markdown file cannot be read, that beat is logged as a warning
  and the next interval tries again.

## Examples

```bash
cargo run --example demo
cargo run --example simulation
```

## License

MIT — see [LICENSE](LICENSE).

## Author

**John McConnell** — [@micro-tech](https://github.com/micro-tech)
