# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-21

Cleanup release. Nothing public was removed or renamed; the original
callback API works exactly as before.

### Added
- `Beat` struct and `Hartbeat::set_beat_callback` — tick count, uptime,
  UTC Unix timestamp, and local time formatted in the configured timezone
- `parse_timezone_offset` — common abbreviations (`EST`, `EDT`, `PST`, ...)
  and explicit offsets (`+05:00`) parse as fixed offsets
- `is_heartbeat_missed` watchdog helper (overdue after three intervals)
- `from_config` accepts both flat TOML and fields nested under
  `[heartbeat]`; `timezone` defaults to `"UTC"`

### Fixed
- The shipped `config.toml` / README quick-start shape (`[heartbeat]`
  nested) previously failed to load
- Timezone abbreviations previously fell back to UTC silently; the old
  callback timestamp is now documented as what it always was — Unix
  seconds, UTC
- `stop()` then `start()` now beats again; double `start()` no longer
  spawns a second thread; `stop()` is noticed within ~50ms instead of
  after a full interval; `interval_secs = 0` is clamped to 1 instead of
  busy-looping; callbacks set after `start()` take effect on the next beat
- Homepage/repository URLs point at github.com/micro-tech/hartbeat

### Removed
- The `tokio` dependency and the simulation binary that was its only user
  (now `examples/simulation.rs`, std threads). The library never needed
  an async runtime.

## [0.1.0] - 2026-02-27

### Added
- Initial release of Hartbeat
- Markdown-based health reporting system
- Configurable heartbeat intervals via TOML
- Timezone support using chrono
- Callback mechanism for A2A (Agent-to-Agent) communication
- Graceful shutdown with atomic operations
- Thread-based heartbeat emission
- Configuration loading from `config.toml`
- Example heartbeat markdown file
- Comprehensive documentation and README
- MIT License

### Features
- Emits heartbeat on startup
- Periodic reloading and emission of markdown content
- Timestamp adjustment for specified timezones
- Logging support via `log` crate
- Error handling for file operations

### Documentation
- Complete README with usage examples
- API documentation
- Configuration guide
- Use case examples for LLM/AI agents
- Example code in `examples/demo.rs`

### Technical
- Built with Rust 2021 edition
- Thread-based emission (the tokio dependency was dropped in 0.2.0)
- Serde for configuration deserialization
- Chrono for timezone handling
- Atomic operations for thread-safe shutdown

---

**Note**: This is the initial release. API is subject to change before 1.0.0.

[Unreleased]: https://github.com/micro-tech/hartbeat/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/micro-tech/hartbeat/releases/tag/v0.2.0
[0.1.0]: https://github.com/micro-tech/hartbeat/releases/tag/v0.1.0