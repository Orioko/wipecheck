pub mod actions;
pub mod backup;
mod browsers;
mod context;
mod detectors;
mod files;
mod finding;
mod git;
mod message;
pub mod model;
mod mozilla;
mod process;
pub mod restore;
#[cfg(feature = "demo")]
pub mod sandbox;
mod scan;
mod skip;
mod steam;
pub mod system;
mod tree;
mod vault;
mod wide;
pub mod winget;

pub use finding::{CopyPlan, Finding};
pub use message::Message;
pub use scan::{ScanResult, scan};
pub use skip::SkippedFolders;
pub use vault::LockedKey;
