//! The program itself lies next to the copies, so a new Windows needs nothing but the drive.

use std::env;
use std::path::Path;

use wipecheck_core::backup::place_program;

/// The copy is complete without the program, so an error only means that it is not there.
pub fn carry_program(copy: &Path) -> bool {
    let place = || {
        let program = env::current_exe().ok()?;
        place_program(&program, copy.parent()?).ok()
    };
    !tauri::is_dev() && place().is_some()
}
