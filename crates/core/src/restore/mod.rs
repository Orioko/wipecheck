//! Puts the files of a copy back to where they were, also when Windows or the whole PC is new.
//!
//! Nothing that is on the PC gets lost: a file that differs from the saved one stays, unless the user wants the saved
//! one, and then it moves to a folder of its own.

mod aside;
mod bring;
mod checksums;
mod fill;
mod model;
mod place;
mod plan;
mod profiles;
mod put;
mod run;
mod saved;
mod source;
mod space;
mod startup;
mod unit;

pub use model::{DifferentFiles, FailedItem, FoundCopy, MovedDrive, RestoreItem, RestoreReport, RestoreSummary};
pub use place::MovedDrives;
pub use plan::RestorePlan;
pub use run::restore;
pub use source::{Source, find_sources, locate_sources};
