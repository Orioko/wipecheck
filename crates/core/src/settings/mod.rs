//! Settings that Windows keeps outside of the folders of the user. A copy gets them as files that Windows can read without
//! this program.

mod document;
mod hosts;
mod known;
mod networks;
mod part;
mod put_keys;
mod reg_file;
mod registry;
mod source;
mod tasks;
mod variables;
mod wlan;

pub use document::{Document, ReadSettings};
pub use known::KNOWN_KEYS;
pub use networks::Networks;
pub use part::Part;
pub use registry::Registry;
pub use source::{Homes, PutSettings, SettingsSource};
pub use tasks::Tasks;
