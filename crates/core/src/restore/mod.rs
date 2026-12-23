//! Puts the files of a copy back to where they were, also when Windows or the whole PC is new.
//!
//! Nothing that is on the PC gets lost: a file that differs from the saved one stays, unless the user wants the saved
//! one, and then it moves to a folder of its own.

mod aside;
mod bring;
mod checksums;
mod choices;
mod fill;
mod listing;
mod model;
mod place;
mod plan;
mod profiles;
mod put;
mod run;
mod same;
mod saved;
mod settings;
mod source;
mod space;
mod startup;
mod unit;

pub(crate) use checksums::Checksums;
pub use choices::Choices;
pub use model::{
    DifferentFiles, FailedItem, FoundCopy, MovedDrive, PasswordNeed, RestoreItem, RestoreReport, RestoreSummary,
};
pub use place::MovedDrives;
pub(crate) use place::root_of;
pub use plan::RestorePlan;
pub use run::restore;
pub(crate) use same::has_same_content;
pub(crate) use saved::{Identity, SavedItem, choose_newest, identity_of};
pub(crate) use source::{SavedCopy, USUAL_FOLDER, show_time, sources_of};
pub use source::{Source, find_sources, locate_sources};
