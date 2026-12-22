//! What the app knows about the PC. The demo build replaces it with a made-up profile.

#[cfg(feature = "demo")]
mod demo;
#[cfg(not(feature = "demo"))]
mod real;

#[cfg(feature = "demo")]
pub use demo::{
    list_copy_drives, load_drives, load_new_system, load_system, place_copy, settings_folder, windows_installed_at,
};
#[cfg(not(feature = "demo"))]
pub use real::{
    list_copy_drives, load_drives, load_new_system, load_system, place_copy, settings_folder, windows_installed_at,
};
