use std::cell::Cell;
use std::ffi::c_void;
use std::io;
use std::path::Path;
use std::ptr;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Storage::FileSystem::{CopyFileExW, PROGRESS_CANCEL, PROGRESS_CONTINUE};

use super::monitor::CopyMonitor;
use crate::wide::to_wide_path;

struct Transfer<'a> {
    monitor: &'a CopyMonitor<'a>,
    copied: Cell<u64>,
}

unsafe extern "system" fn on_progress(
    _file_size: i64,
    copied: i64,
    _stream_size: i64,
    _stream_copied: i64,
    _stream: u32,
    _reason: u32,
    _source: HANDLE,
    _target: HANDLE,
    data: *const c_void,
) -> u32 {
    // SAFETY: `data` points to the `Transfer` that `copy_file` keeps alive during the whole copy.
    let transfer = unsafe { &*data.cast::<Transfer>() };
    let copied = copied.unsigned_abs();
    transfer.monitor.add(copied.saturating_sub(transfer.copied.replace(copied)));
    if transfer.monitor.is_cancelled() { PROGRESS_CANCEL } else { PROGRESS_CONTINUE }
}

/// Unlike `fs::copy`, reports progress inside a file and can stop in the middle of it.
pub fn copy_file(source: &Path, target: &Path, monitor: &CopyMonitor) -> io::Result<()> {
    let transfer = Transfer { monitor, copied: Cell::new(0) };
    let source = to_wide_path(source);
    let target = to_wide_path(target);
    // SAFETY: both paths end with a zero, and `transfer` outlives the call.
    let succeeded = unsafe {
        CopyFileExW(
            source.as_ptr(),
            target.as_ptr(),
            Some(on_progress),
            ptr::from_ref(&transfer).cast(),
            ptr::null_mut(),
            0,
        )
    };
    if succeeded != 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    monitor.remove(transfer.copied.get());
    Err(error)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::AtomicBool;

    use super::*;

    #[test]
    fn a_stopped_file_leaves_nothing_behind() {
        let folder = tempfile::tempdir().unwrap();
        let (source, target) = (folder.path().join("video.mp4"), folder.path().join("copy.mp4"));
        fs::write(&source, vec![1; 3_000_000]).unwrap();
        let is_cancelled = AtomicBool::new(true);
        let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
        assert!(copy_file(&source, &target, &monitor).is_err());
        assert!(!target.exists());
        assert_eq!(monitor.copied(), 0);
    }

    #[test]
    fn names_that_end_with_a_dot_are_copied() {
        let folder = tempfile::tempdir().unwrap();
        let (source, target) = (folder.path().join("notes"), folder.path().join("notes."));
        fs::write(&source, "demo").unwrap();
        let is_cancelled = AtomicBool::new(false);
        let monitor = CopyMonitor::new(0, &is_cancelled, &|_| {});
        copy_file(&source, &target, &monitor).unwrap();
        let names: Vec<_> = fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(names, ["notes", "notes."]);
        assert_eq!(monitor.copied(), 4);
        fs::remove_file(format!(r"\\?\{}", target.display())).unwrap();
    }
}
