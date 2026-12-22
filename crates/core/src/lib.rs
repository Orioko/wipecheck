mod context;
mod detectors;
mod files;
mod finding;
mod git;
pub mod model;
mod scan;
pub mod system;
mod text;
mod tree;

pub use finding::{CopyPlan, Finding};
pub use scan::{ScanResult, scan};
