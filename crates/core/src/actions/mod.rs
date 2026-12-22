//! What the buttons of the report do. Every action starts from a finding, never from a path that the interface sends.

mod browser;
mod close_app;
mod docker;
mod explorer;
mod program;
mod recovery_key;
mod trust;
mod wsl;

pub use browser::{browser_page, open_browser};
pub use close_app::close_app;
pub use docker::open_docker;
pub use explorer::{open_file, open_folder, open_page, show_in_folder};
pub use recovery_key::find_recovery_key;
pub use trust::trust_repo;
pub use wsl::export_wsl;
