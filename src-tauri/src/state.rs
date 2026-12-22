use std::sync::{Mutex, MutexGuard, TryLockError};

use wipecheck_core::Finding;

/// Holding the findings also means that a scan or a copy is running.
#[derive(Default)]
pub struct AppState(Mutex<Vec<Finding>>);

impl AppState {
    pub fn lock(&self) -> Result<MutexGuard<'_, Vec<Finding>>, String> {
        match self.0.try_lock() {
            Ok(findings) => Ok(findings),
            Err(TryLockError::Poisoned(poisoned)) => Ok(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => Err("Another scan or copy is still running".to_owned()),
        }
    }
}
