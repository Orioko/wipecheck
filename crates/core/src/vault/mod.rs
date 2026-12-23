//! Copies with a password. Their files are in the format of age, so other programs can open them too:
//! <https://age-encryption.org>.

mod key;
mod keys;
mod locked_key;
mod name;
mod sealed_copy;

pub use key::{Key, can_hold};
pub use keys::Keys;
pub use locked_key::{KEY_FILES, LockedKey, has_key};
pub use name::{plain_inside, sealed_folder, sealed_path};
pub use sealed_copy::{open_checked, seal_checked, seal_content};
