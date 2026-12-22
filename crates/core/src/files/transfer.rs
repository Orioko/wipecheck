use std::io::{self, ErrorKind, Read, Write};

use super::monitor::CopyMonitor;

pub const PART: usize = 1 << 16;

/// Hands the content over part by part, so that it can report progress and stop in the middle.
pub fn transfer(mut from: impl Read, mut to: impl Write, monitor: &CopyMonitor, count: impl Fn(u64)) -> io::Result<()> {
    let mut part = vec![0; PART];
    loop {
        if monitor.is_cancelled() {
            return Err(ErrorKind::Interrupted.into());
        }
        let size = from.read(&mut part)?;
        if size == 0 {
            return Ok(());
        }
        to.write_all(&part[..size])?;
        count(size as u64);
    }
}
