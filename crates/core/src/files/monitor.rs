use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

const NOTICE_INTERVAL: Duration = Duration::from_millis(100);

/// Counts copied bytes across threads and tells them when to stop.
pub struct CopyMonitor<'a> {
    is_cancelled: &'a AtomicBool,
    copied: AtomicU64,
    notify: &'a (dyn Fn(u64) + Sync),
    last_notice: Mutex<Instant>,
}

impl<'a> CopyMonitor<'a> {
    pub fn new(already_copied: u64, is_cancelled: &'a AtomicBool, notify: &'a (dyn Fn(u64) + Sync)) -> Self {
        Self { is_cancelled, copied: AtomicU64::new(already_copied), notify, last_notice: Mutex::new(Instant::now()) }
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }

    pub fn copied(&self) -> u64 {
        self.copied.load(Ordering::Relaxed)
    }

    pub fn add(&self, bytes: u64) {
        let copied = self.copied.fetch_add(bytes, Ordering::Relaxed) + bytes;
        let Ok(mut last_notice) = self.last_notice.try_lock() else { return };
        if last_notice.elapsed() >= NOTICE_INTERVAL {
            *last_notice = Instant::now();
            (self.notify)(copied);
        }
    }

    pub fn remove(&self, bytes: u64) {
        self.copied.fetch_sub(bytes, Ordering::Relaxed);
    }
}
