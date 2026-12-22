use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, MutexGuard, TryLockError};

use wipecheck_core::Finding;

#[derive(Default)]
pub struct AppState {
    /// Holding the findings also means that a scan or a copy is running.
    findings: Mutex<Vec<Finding>>,
    pub is_backup_cancelled: AtomicBool,
    pub last_backup: Mutex<Option<PathBuf>>,
}

impl AppState {
    pub fn lock(&self) -> Result<MutexGuard<'_, Vec<Finding>>, String> {
        match self.findings.try_lock() {
            Ok(findings) => Ok(findings),
            Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => Err("Another scan or copy is still running".to_owned()),
        }
    }
}
