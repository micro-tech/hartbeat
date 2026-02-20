// Hartbeat for LLM/Agents (Rust 2024 Edition ready)
//  Advanced hartbeat mechanism:
// - Emits on startup.
// - Reloads `hartbeat.md` at intervals.
// - Sends MD content + timestamp to callback (for A2A/LLM integration).
// - Loads config from `config.toml`.
// - Graceful shutdown with Arc<AtomicBool>.
// - Uses std::time for timestamps (no chrono dep).

use log::{info, warn};
use std::error::Error;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

pub type Callback = Option<Arc<dyn Fn(&str, u64) + Send + Sync + 'static>>;

#[derive(serde::Deserialize)]
pub struct Config {
    pub name: String,
    pub md_path: String,
    pub interval_secs: u64,
    pub callback: Option<String>, // Optional, for future
}

pub struct Hartbeat {
    name: String,
    md_path: String,
    interval_secs: u64,
    shutdown: Arc<AtomicBool>,
    callback: Callback,
}

impl Hartbeat {
    /// Create new Hartbeat.
    pub fn new(name: String, md_path: String, interval_secs: u64) -> Self {
        let shutdown = Arc::new(AtomicBool::new(false));
        Self {
            name,
            md_path,
            interval_secs,
            shutdown: shutdown.clone(),
            callback: None,
        }
    }

    /// Load from config.toml
    pub fn from_config(config_path: &str) -> Result<Self, Box<dyn Error>> {
        let config_str = fs::read_to_string(config_path)?;
        let config: Config = toml::from_str(&config_str)?;
        let hb = Self::new(config.name, config.md_path, config.interval_secs);
        // TODO: parse callback if provided
        Ok(hb)
    }

    /// Set callback for A2A/LLM (receives MD content and timestamp)
    pub fn set_callback(&mut self, cb: impl Fn(&str, u64) + Send + Sync + 'static) {
        self.callback = Some(Arc::new(cb));
    }

    /// Start hartbeat (initial emit + background thread)
    pub fn start(&self) {
        info!(
            "🚀 {} Hartbeat started. MD: {}, Interval: {}s",
            self.name, self.md_path, self.interval_secs
        );

        // Initial
        let _ = self.emit_hartbeat();

        // Background
        let name = self.name.clone();
        let md_path = self.md_path.clone();
        let interval = Duration::from_secs(self.interval_secs);
        let shutdown = Arc::clone(&self.shutdown);
        let callback = self.callback.clone(); // Now clones fine (Option<Arc>)

        thread::spawn(move || {
            loop {
                thread::sleep(interval);
                if shutdown.load(Ordering::Relaxed) {
                    info!("🛑 {} heartbeat thread stopped.", name);
                    break;
                }
                if let Err(e) = emit_inner(&name, &md_path, &callback) {
                    warn!("Hartbeat emit failed: {}", e);
                }
            }
        });
    }

    /// Stop gracefully
    pub fn stop(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
        info!("🛑 Signaled stop for {}", self.name);
    }

    fn emit_heartbeat(&self) -> Result<(), Box<dyn Error>> {
        emit_inner(&self.name, &self.md_path, &self.callback)
    }
}

fn emit_inner(name: &str, md_path: &str, callback: &Callback) -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string(md_path)?;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    info!("💓 {} alive @ {}s\nMD:\n{}", name, ts, content.trim());

    // Send to LLM/Agent via callback (A2A ready)
    if let Some(cb) = callback {
        cb(&content, ts);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emit() {
        let hb = Hartbeat::new("test".to_string(), "heartbeat.md".to_string(), 1);
        let result = hb.emit_heartbeat();
        assert!(result.is_ok());
    }
}
