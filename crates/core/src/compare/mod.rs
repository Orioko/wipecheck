//! Tells what the last copy already has, so a copy that was made weeks ago still counts for what has not changed.
//!
//! An item is saved only if every file that a copy would take now is in a copy as it is. In doubt it is not saved.

mod check;
mod content;
mod damage;
mod item;
mod model;
mod own;
mod settings;
mod version;

pub use check::check_copies;
pub use damage::Damage;
pub use model::{ChangedItem, ComparedFolder, Comparison, CopyCheck};
pub use own::{Compared, OwnCopies};
