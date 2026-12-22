use std::path::Path;

use crate::files::resolve::resolve;

const STARTUP: [&str; 3] = ["start menu", "programs", "startup"];

/// Programs in this folder start together with Windows. Wipecheck never saves them, so if a copy has something for it,
/// somebody has changed the copy.
pub fn is_startup(folder: &Path) -> bool {
    let real = resolve(folder);
    let names: Vec<_> = real.iter().map(|name| name.to_string_lossy().to_lowercase()).collect();
    names.windows(STARTUP.len()).any(|part| part == STARTUP)
}
