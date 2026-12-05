//! Simple file logger for diagnosing netplay issues.
//!
//! One file per process (filename tagged with the player index so two
//! loopback processes don't clobber each other).
//!
//! Writes are buffered: netplay logs several lines every frame and many more
//! during a rollback resim, and flushing each one was a disk syscall inside
//! the frame-timing-critical path. A background thread flushes every
//! `FLUSH_EVERY`, so a hang still leaves the lines leading up to it on disk;
//! the panic hook and the native crash handler call `flush_from_crash`, and
//! main holds an `ExitGuard`.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

static LOGGER: OnceLock<Mutex<Logger>> = OnceLock::new();

const FLUSH_EVERY: Duration = Duration::from_millis(250);
const BUFFER_BYTES: usize = 64 * 1024;

struct Logger {
    file: BufWriter<File>,
    start: Instant,
}

/// Initialize the global logger. Call once from main, early. `tag` goes into
/// the filename, e.g. "p1" or "p2" or "local".
pub fn init(tag: &str) {
    let filename = format!("debug_{tag}.log");
    match File::create(&filename) {
        Ok(f) => {
            let mut file = BufWriter::with_capacity(BUFFER_BYTES, f);
            let _ = writeln!(
                file,
                "=== freeplay-gametalk debug log ({tag}) opened at wall clock {:?} ===",
                std::time::SystemTime::now()
            );
            let _ = file.flush();
            if LOGGER
                .set(Mutex::new(Logger {
                    file,
                    start: Instant::now(),
                }))
                .is_ok()
            {
                let _ = std::thread::Builder::new()
                    .name("log-flush".into())
                    .spawn(|| loop {
                        std::thread::sleep(FLUSH_EVERY);
                        flush();
                    });
            }
            println!("[log] writing to {filename}");
        }
        Err(e) => eprintln!("[log] failed to open {filename}: {e}"),
    }
}

pub fn write(category: &str, msg: &str) {
    if let Some(lock) = LOGGER.get() {
        if let Ok(mut l) = lock.lock() {
            let t = l.start.elapsed();
            let _ = writeln!(
                l.file,
                "[{:>6}.{:03}] {} {}",
                t.as_secs(),
                t.subsec_millis(),
                category,
                msg
            );
        }
    }
}

/// Push buffered lines to disk. Call before `process::exit`, which skips the
/// `ExitGuard` in main.
pub fn flush() {
    if let Some(Ok(mut l)) = LOGGER.get().map(|m| m.lock()) {
        let _ = l.file.flush();
    }
}

/// `flush` for the panic hook and the native crash handler: `try_lock`, so a
/// crash while some thread holds the logger can't deadlock. Losing the flush
/// in that case is the lesser evil.
pub fn flush_from_crash() {
    if let Some(Ok(mut l)) = LOGGER.get().map(|m| m.try_lock()) {
        let _ = l.file.flush();
    }
}

/// Flushes on drop. Statics are never dropped, so main holds one of these
/// to get the tail of the log onto disk on every ordinary return.
pub struct ExitGuard;

impl Drop for ExitGuard {
    fn drop(&mut self) {
        flush();
    }
}

/// Convenience macro so call sites read clean:  log!("input", "P1 Up pressed");
#[macro_export]
macro_rules! dlog {
    ($cat:literal, $($arg:tt)*) => {{
        $crate::log::write($cat, &format!($($arg)*));
    }};
}
