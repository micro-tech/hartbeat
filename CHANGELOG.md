# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned
- HTTP/REST callback support for A2A communication
- WebSocket streaming for real-time monitoring
- Prometheus metrics integration
- Custom serialization formats (JSON, YAML)
- Health check aggregation for multiple instances
- Dashboard UI for visualization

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
- Zero-configuration quick start capability

### Documentation
- Complete README with usage examples
- API documentation
- Configuration guide
- Use case examples for LLM/AI agents
- Example code in `examples/demo.rs`

### Technical
- Built with Rust 2021 edition
- Uses tokio for async operations
- Serde for configuration deserialization
- Chrono for timezone handling
- Atomic operations for thread-safe shutdown

---

**Note**: This is the initial release. API is subject to change before 1.0.0.

[Unreleased]: https://github.com/microtech/hartbeat/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/microtech/hartbeat/releases/tag/v0.1.0