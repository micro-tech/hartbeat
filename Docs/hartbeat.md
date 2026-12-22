# Hartbeat

A small Rust crate providing heartbeat functionality for LLM/AI agents.
On start and then once per interval, it re-reads a Markdown status file
and passes the content to a callback.

This document describes the API as it actually exists. For the full
reference see the [README](../README.md) and
[docs.rs/hartbeat](https://docs.rs/hartbeat).

## Installation

```toml
[dependencies]
hartbeat = "0.2"
```

## Usage

```rust
use hartbeat::Hartbeat;

fn main() {
    let mut hb = Hartbeat::new(
        "my-agent".to_string(),
        "heartbeat.md".to_string(),
        30,
        "EST".to_string(),
    );

    hb.set_beat_callback(|beat| {
        println!("#{} at {} ({})", beat.tick, beat.local_time, beat.timezone);
        println!("{}", beat.content);
    });

    hb.start(); // initial beat + background thread
    // ... application work ...
    hb.stop();
}
```

Or load from TOML (flat or nested under `[heartbeat]`):

```rust
let hb = Hartbeat::from_config("config.toml").expect("config");
```

## Notes

- One background thread; no async runtime, no network I/O.
- Timezones are fixed offsets (`EST` is always UTC-5; use `EDT` in
  daylight time). The original callback's timestamp is Unix seconds, UTC.
- `stop()` is noticed promptly; `start()` after `stop()` restarts with
  tick and uptime reset. Double `start()` is a no-op.
