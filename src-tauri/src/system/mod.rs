//! What the app knows about the PC. The demo build replaces it with a made-up profile.

#[cfg(feature = "demo")]
mod demo;
#[cfg(not(feature = "demo"))]
mod real;

#[cfg(feature = "demo")]
pub use demo::{load_drives, load_system, place_copy, settings_folder};
#[cfg(not(feature = "demo"))]
pub use real::{load_drives, load_system, place_copy, settings_folder};
