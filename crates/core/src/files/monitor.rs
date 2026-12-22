use std::cell::Cell;
use std::io;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

const NOTICE_INTERVAL: Duration = Duration::from_millis(100);

/// Counts bytes across threads and tells them when to stop. Every file is written and then read again to check it, so
/// each of the two is half of the work.
pub struct CopyMonitor<'a> {
    is_cancelled: &'a AtomicBool,
    already_copied: u64,
    copied: AtomicU64,
    checked: AtomicU64,
    notify: &'a (dyn Fn(u64) + Sync),
    last_notice: Mutex<Instant>,
}

fn count<T>(
    add: &dyn Fn(u64),
    take_back: &dyn Fn(u64),
    work: impl FnOnce(&dyn Fn(u64)) -> io::Result<T>,
) -> io::Result<(T, u64)> {
    let done = Cell::new(0);
    let result = work(&|bytes| {
        done.set(done.get() + bytes);
        add(bytes);
    });
    if result.is_err() {
        take_back(done.get());
    }
    result.map(|value| (value, done.get()))
}

impl<'a> CopyMonitor<'a> {
    pub fn new(already_copied: u64, is_cancelled: &'a AtomicBool, notify: &'a (dyn Fn(u64) + Sync)) -> Self {
        let last_notice = Mutex::new(Instant::now());
        Self {
            is_cancelled,
            already_copied,
            copied: AtomicU64::new(0),
            checked: AtomicU64::new(0),
            notify,
            last_notice,
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }

    pub fn copied(&self) -> u64 {
        self.already_copied + self.copied.load(Ordering::Relaxed)
    }

    fn done(&self) -> u64 {
        self.already_copied + (self.copied.load(Ordering::Relaxed) + self.checked.load(Ordering::Relaxed)) / 2
    }

    fn give_notice(&self) {
        let Ok(mut last_notice) = self.last_notice.try_lock() else { return };
        if last_notice.elapsed() >= NOTICE_INTERVAL {
            *last_notice = Instant::now();
            (self.notify)(self.done());
        }
    }

    pub fn add(&self, bytes: u64) {
        self.copied.fetch_add(bytes, Ordering::Relaxed);
        self.give_notice();
    }

    pub fn remove(&self, bytes: u64) {
        self.copied.fetch_sub(bytes, Ordering::Relaxed);
    }

    pub fn add_checked(&self, bytes: u64) {
        self.checked.fetch_add(bytes, Ordering::Relaxed);
        self.give_notice();
    }

    pub fn remove_checked(&self, bytes: u64) {
        self.checked.fetch_sub(bytes, Ordering::Relaxed);
    }

    /// Counts what `work` copies, and takes it back if the work fails. Returns the count too.
    pub fn count_copied<T>(&self, work: impl FnOnce(&dyn Fn(u64)) -> io::Result<T>) -> io::Result<(T, u64)> {
        count(&|bytes| self.add(bytes), &|bytes| self.remove(bytes), work)
    }

    pub fn count_checked<T>(&self, work: impl FnOnce(&dyn Fn(u64)) -> io::Result<T>) -> io::Result<(T, u64)> {
        count(&|bytes| self.add_checked(bytes), &|bytes| self.remove_checked(bytes), work)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_done_only_when_it_is_checked() {
        let is_cancelled = AtomicBool::new(false);
        let monitor = CopyMonitor::new(10, &is_cancelled, &|_| {});
        monitor.add(8);
        assert_eq!((monitor.copied(), monitor.done()), (18, 14));
        monitor.add_checked(8);
        assert_eq!((monitor.copied(), monitor.done()), (18, 18));
    }
}
