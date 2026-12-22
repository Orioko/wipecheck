pub mod backup;
mod context;
mod detectors;
mod files;
mod finding;
mod git;
pub mod model;
#[cfg(feature = "demo")]
pub mod sandbox;
mod scan;
pub mod system;
mod text;
mod tree;
mod wide;

pub use finding::{CopyPlan, Finding};
pub use scan::{ScanResult, scan};
