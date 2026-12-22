//! Hartbeat: a small Markdown-file heartbeat for LLM/AI agents.
//!
//! On [`Hartbeat::start`] and then once per interval, hartbeat re-reads a
//! Markdown status file and passes its content to a callback (and the `log`
//! crate). That is the whole crate: a background thread, no async runtime,
//! no network I/O.
//!
//! ```no_run
//! use hartbeat::Hartbeat;
//!
//! let mut hb = Hartbeat::new(
//!     "Agent-1".to_string(),
//!     "status.md".to_string(),
//!     30,
//!     "EST".to_string(),
//! );
//! hb.set_callback(|content, timestamp, timezone| {
//!     println!("heartbeat at {timestamp} ({timezone}): {content}");
//! });
//! hb.start();
//! // ... application work ...
//! hb.stop();
//! ```
//!
//! The `timestamp` passed to the original callback is a Unix timestamp in
//! UTC seconds; a Unix timestamp does not change with timezone. Use
//! [`Hartbeat::set_beat_callback`] to also receive the tick count, uptime,
//! and the local time formatted in the configured timezone.
//!
//! Timezones are fixed offsets: common abbreviations (`UTC`, `EST`, `EDT`,
//! `CST`, `PST`, ...) and explicit offsets (`+05:00`, `-08:00`) are
//! accepted, but there is no daylight-saving switching — `EST` is always
//! UTC-5, so use `EDT` (UTC-4) during daylight time if that is what you mean.

use log::{info, warn};
use std::error::Error;
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// The original callback: Markdown content, Unix timestamp (UTC seconds),
/// and the configured timezone string.
pub type Callback = Option<Arc<dyn Fn(&str, u64, &str) + Send + Sync + 'static>>;

/// The additive callback receiving a full [`Beat`].
pub type BeatCallback = Option<Arc<dyn Fn(&Beat) + Send + Sync + 'static>>;

/// One heartbeat emission, as passed to [`Hartbeat::set_beat_callback`].
#[derive(Debug, Clone)]
pub struct Beat {
    /// Name of the hartbeat instance.
    pub name: String,
    /// Markdown content read from the status file.
    pub content: String,
    /// Unix timestamp of the beat, in UTC seconds.
    pub timestamp_unix: u64,
    /// The configured timezone string, as given.
    pub timezone: String,
    /// Beat time formatted in the configured timezone,
    /// e.g. `2026-12-21 22:00:00 -05:00`.
    pub local_time: String,
    /// Beat number within this run, starting at 1 for the initial emit.
    pub tick: u64,
    /// Time since this run started.
    pub uptime: Duration,
}

fn default_timezone() -> String {
    "UTC".to_string()
}

/// Configuration, as loaded by [`Hartbeat::from_config`].
///
/// The TOML file may be flat or nested under a `[heartbeat]` table; both
/// shapes load. `timezone` defaults to `"UTC"` when omitted.
#[derive(serde::Deserialize)]
pub struct Config {
    pub name: String,
    pub md_path: String,
    pub interval_secs: u64,
    pub callback: Option<String>, // Reserved; not interpreted.
    #[serde(default = "default_timezone")]
    pub timezone: String,
}

/// Parse a timezone string into a fixed offset.
///
/// Accepts common abbreviations (`UTC`, `GMT`, `EST`, `EDT`, `CST`, `CDT`,
/// `MST`, `MDT`, `PST`, `PDT`, `AKST`, `AKDT`, `HST`, `BST`, `CET`, `CEST`)
/// and explicit offsets (`+05:00`, `-08:00`, `+05`, `-0500`). Abbreviations
/// are fixed offsets with no daylight-saving switching. Returns `None` for
/// anything unrecognized.
pub fn parse_timezone_offset(timezone: &str) -> Option<chrono::FixedOffset> {
    let tz = timezone.trim();
    let hours = |h: i32| chrono::FixedOffset::east_opt(h * 3600);
    match tz.to_ascii_uppercase().as_str() {
        "UTC" | "GMT" | "Z" => hours(0),
        "EST" => hours(-5),
        "EDT" => hours(-4),
        "CST" => hours(-6),
        "CDT" => hours(-5),
        "MST" => hours(-7),
        "MDT" => hours(-6),
        "PST" => hours(-8),
        "PDT" => hours(-7),
        "AKST" => hours(-9),
        "AKDT" => hours(-8),
        "HST" => hours(-10),
        "BST" => hours(1),
        "CET" => hours(1),
        "CEST" => hours(2),
        _ => parse_offset_str(tz),
    }
}

fn parse_offset_str(s: &str) -> Option<chrono::FixedOffset> {
    if let Ok(offset) = s.parse::<chrono::FixedOffset>() {
        return Some(offset);
    }
    // "+05", "-08", "+0530", "-0500"
    let (sign, rest) = match s.strip_prefix('+') {
        Some(rest) => (1, rest),
        None => (-1, s.strip_prefix('-')?),
    };
    let (hh, mm) = match rest.len() {
        1 | 2 => (rest.parse::<i32>().ok()?, 0),
        4 => (
            rest[..2].parse::<i32>().ok()?,
            rest[2..].parse::<i32>().ok()?,
        ),
        _ => return None,
    };
    if hh > 23 || mm > 59 {
        return None;
    }
    chrono::FixedOffset::east_opt(sign * (hh * 3600 + mm * 60))
}

/// Whether a heartbeat is overdue: more than three intervals have passed
/// since `last_beat_unix` as of `now_unix` (both Unix seconds, UTC).
pub fn is_heartbeat_missed(last_beat_unix: u64, interval_secs: u64, now_unix: u64) -> bool {
    now_unix.saturating_sub(last_beat_unix) > interval_secs.saturating_mul(3)
}

struct Shared {
    shutdown: AtomicBool,
    running: AtomicBool,
    generation: AtomicU64,
    tick: AtomicU64,
    started_at: Mutex<Option<Instant>>,
    callback: Mutex<Callback>,
    beat_callback: Mutex<BeatCallback>,
}

pub struct Hartbeat {
    name: String,
    md_path: String,
    interval_secs: u64,
    timezone: String,
    shared: Arc<Shared>,
}

impl Hartbeat {
    /// Create a new Hartbeat. `interval_secs` is clamped to at least 1 so a
    /// zero interval cannot busy-loop re-reading the file.
    pub fn new(name: String, md_path: String, interval_secs: u64, timezone: String) -> Self {
        Self {
            name,
            md_path,
            interval_secs: interval_secs.max(1),
            timezone,
            shared: Arc::new(Shared {
                shutdown: AtomicBool::new(false),
                running: AtomicBool::new(false),
                generation: AtomicU64::new(0),
                tick: AtomicU64::new(0),
                started_at: Mutex::new(None),
                callback: Mutex::new(None),
                beat_callback: Mutex::new(None),
            }),
        }
    }

    /// Load from a TOML config file. Both the flat shape and fields nested
    /// under a `[heartbeat]` table are accepted; `timezone` defaults to
    /// `"UTC"`.
    pub fn from_config(config_path: &str) -> Result<Self, Box<dyn Error>> {
        let config_str = fs::read_to_string(config_path)?;
        let config = parse_config(&config_str)?;
        info!("Loaded config with timezone: {}", config.timezone);
        Ok(Self::new(
            config.name,
            config.md_path,
            config.interval_secs,
            config.timezone,
        ))
    }

    /// Set the original callback (Markdown content, Unix timestamp in UTC
    /// seconds, timezone string). May be called before or after
    /// [`Hartbeat::start`]; a running thread picks up the new callback on
    /// its next beat.
    pub fn set_callback(&mut self, cb: impl Fn(&str, u64, &str) + Send + Sync + 'static) {
        *self.shared.callback.lock().unwrap() = Some(Arc::new(cb));
    }

    /// Set a callback receiving the full [`Beat`] (tick, uptime, local
    /// time). Independent of [`Hartbeat::set_callback`]; both fire when
    /// both are set. May be called before or after [`Hartbeat::start`].
    pub fn set_beat_callback(&mut self, cb: impl Fn(&Beat) + Send + Sync + 'static) {
        *self.shared.beat_callback.lock().unwrap() = Some(Arc::new(cb));
    }

    /// Start emitting: one beat immediately, then one per interval on a
    /// background thread. Calling `start` while already running is a
    /// no-op (it does not spawn a second thread). After [`Hartbeat::stop`],
    /// `start` begins a fresh run with tick and uptime reset.
    pub fn start(&self) {
        if self.shared.running.swap(true, Ordering::SeqCst) {
            warn!("{} Hartbeat already running; ignoring start", self.name);
            return;
        }
        self.shared.shutdown.store(false, Ordering::SeqCst);
        let generation = self.shared.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.shared.tick.store(0, Ordering::SeqCst);
        *self.shared.started_at.lock().unwrap() = Some(Instant::now());

        info!(
            "🚀 {} Hartbeat started. MD: {}, Interval: {}s",
            self.name, self.md_path, self.interval_secs
        );

        if let Err(e) = self.emit_hartbeat() {
            warn!("Hartbeat initial emit failed: {}", e);
        }

        let name = self.name.clone();
        let md_path = self.md_path.clone();
        let timezone = self.timezone.clone();
        let interval = Duration::from_secs(self.interval_secs);
        let shared = Arc::clone(&self.shared);

        thread::spawn(move || loop {
            // Sleep in short chunks so stop() is noticed promptly instead
            // of after a full interval.
            let deadline = Instant::now() + interval;
            while Instant::now() < deadline {
                if shared.shutdown.load(Ordering::SeqCst)
                    || shared.generation.load(Ordering::SeqCst) != generation
                {
                    info!("🛑 {} heartbeat thread stopped.", name);
                    return;
                }
                thread::sleep(Duration::from_millis(50).min(deadline - Instant::now()));
            }
            if shared.shutdown.load(Ordering::SeqCst)
                || shared.generation.load(Ordering::SeqCst) != generation
            {
                info!("🛑 {} heartbeat thread stopped.", name);
                return;
            }
            if let Err(e) = emit_inner(&name, &md_path, &timezone, &shared) {
                warn!("Hartbeat emit failed: {}", e);
            }
        });
    }

    /// Stop the background thread. It notices within ~50ms regardless of
    /// the interval. A later [`Hartbeat::start`] restarts cleanly.
    pub fn stop(&self) {
        self.shared.shutdown.store(true, Ordering::SeqCst);
        self.shared.running.store(false, Ordering::SeqCst);
        info!("🛑 Signaled stop for {}", self.name);
    }

    fn emit_hartbeat(&self) -> Result<(), Box<dyn Error>> {
        emit_inner(&self.name, &self.md_path, &self.timezone, &self.shared)
    }
}

fn parse_config(config_str: &str) -> Result<Config, Box<dyn Error>> {
    let table: toml::Table = toml::from_str(config_str)?;
    for key in ["heartbeat", "hartbeat"] {
        if let Some(nested) = table.get(key) {
            return Ok(nested.clone().try_into()?);
        }
    }
    Ok(table.try_into()?)
}

fn emit_inner(
    name: &str,
    md_path: &str,
    timezone: &str,
    shared: &Shared,
) -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string(md_path)?;
    let timestamp_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();

    let offset = parse_timezone_offset(timezone).unwrap_or_else(|| {
        warn!("Invalid timezone {}, falling back to UTC", timezone);
        chrono::FixedOffset::east_opt(0).unwrap()
    });
    let local_time = chrono::DateTime::from_timestamp(timestamp_unix as i64, 0)
        .map(|dt| {
            dt.with_timezone(&offset)
                .format("%Y-%m-%d %H:%M:%S %:z")
                .to_string()
        })
        .unwrap_or_default();

    let tick = shared.tick.fetch_add(1, Ordering::SeqCst) + 1;
    let uptime = shared
        .started_at
        .lock()
        .unwrap()
        .map(|started| started.elapsed())
        .unwrap_or_default();

    info!(
        "💓 {} alive @ {} ({})\nMD:\n{}",
        name,
        local_time,
        timezone,
        content.trim()
    );

    let beat = Beat {
        name: name.to_string(),
        content: content.clone(),
        timestamp_unix,
        timezone: timezone.to_string(),
        local_time,
        tick,
        uptime,
    };

    let callback = shared.callback.lock().unwrap().clone();
    if let Some(cb) = callback {
        cb(&content, timestamp_unix, timezone);
    }
    let beat_callback = shared.beat_callback.lock().unwrap().clone();
    if let Some(cb) = beat_callback {
        cb(&beat);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicUsize;

    fn temp_file(test: &str, ext: &str, contents: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "hartbeat-test-{}-{}.{}",
            std::process::id(),
            test,
            ext
        ));
        fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn config_flat_and_nested_both_load() {
        let flat = temp_file(
            "flat",
            "toml",
            "name = \"Flat\"\nmd_path = \"status.md\"\ninterval_secs = 5\ntimezone = \"EST\"\n",
        );
        let hb = Hartbeat::from_config(flat.to_str().unwrap()).unwrap();
        assert_eq!(hb.name, "Flat");
        assert_eq!(hb.timezone, "EST");
        assert_eq!(hb.interval_secs, 5);

        let nested = temp_file(
            "nested",
            "toml",
            "[heartbeat]\nname = \"Nested\"\nmd_path = \"status.md\"\ninterval_secs = 30\n",
        );
        let hb = Hartbeat::from_config(nested.to_str().unwrap()).unwrap();
        assert_eq!(hb.name, "Nested");
        // timezone omitted -> default
        assert_eq!(hb.timezone, "UTC");
    }

    #[test]
    fn timezone_abbreviations_and_offsets_parse() {
        let secs = |tz: &str| parse_timezone_offset(tz).map(|o| o.local_minus_utc());
        assert_eq!(secs("UTC"), Some(0));
        assert_eq!(secs("EST"), Some(-5 * 3600));
        assert_eq!(secs("EDT"), Some(-4 * 3600));
        assert_eq!(secs("PST"), Some(-8 * 3600));
        assert_eq!(secs("+05:00"), Some(5 * 3600));
        assert_eq!(secs("-08:00"), Some(-8 * 3600));
        assert_eq!(secs("+05"), Some(5 * 3600));
        assert_eq!(secs("-0500"), Some(-5 * 3600));
        assert_eq!(secs("nonsense"), None);
    }

    #[test]
    fn zero_interval_is_clamped() {
        let hb = Hartbeat::new("t".into(), "x.md".into(), 0, "UTC".into());
        assert_eq!(hb.interval_secs, 1);
    }

    #[test]
    fn callback_receives_content_and_beat() {
        let md = temp_file("beat", "md", "# Status: OK\n");
        let mut hb = Hartbeat::new("test".into(), md.to_str().unwrap().into(), 60, "EST".into());

        let seen = Arc::new(Mutex::new(Vec::new()));
        let seen_cb = Arc::clone(&seen);
        hb.set_callback(move |content, ts, tz| {
            seen_cb
                .lock()
                .unwrap()
                .push((content.to_string(), ts, tz.to_string()));
        });
        let beats = Arc::new(Mutex::new(Vec::new()));
        let beats_cb = Arc::clone(&beats);
        hb.set_beat_callback(move |beat| beats_cb.lock().unwrap().push(beat.clone()));

        hb.emit_hartbeat().unwrap();

        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 1);
        assert!(seen[0].0.contains("Status: OK"));
        assert!(seen[0].1 > 0);
        assert_eq!(seen[0].2, "EST");

        let beats = beats.lock().unwrap();
        assert_eq!(beats.len(), 1);
        assert_eq!(beats[0].tick, 1);
        assert!(
            beats[0].local_time.ends_with("-05:00"),
            "{}",
            beats[0].local_time
        );
        assert_eq!(beats[0].timestamp_unix, seen[0].1);
    }

    #[test]
    fn lifecycle_double_start_stop_restart() {
        let md = temp_file("lifecycle", "md", "# alive\n");
        let mut hb = Hartbeat::new("test".into(), md.to_str().unwrap().into(), 60, "UTC".into());
        let count = Arc::new(AtomicUsize::new(0));
        let count_cb = Arc::clone(&count);
        hb.set_callback(move |_, _, _| {
            count_cb.fetch_add(1, Ordering::SeqCst);
        });

        hb.start(); // initial emit
        hb.start(); // guarded: no second thread, no second emit
        assert_eq!(count.load(Ordering::SeqCst), 1);

        hb.stop();
        hb.start(); // restart after stop emits again
        assert_eq!(count.load(Ordering::SeqCst), 2);
        hb.stop();
    }

    #[test]
    fn missed_beat_helper() {
        assert!(!is_heartbeat_missed(100, 30, 190));
        assert!(is_heartbeat_missed(100, 30, 191));
        assert!(!is_heartbeat_missed(100, 30, 50));
    }
}
