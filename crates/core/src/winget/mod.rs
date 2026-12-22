//! Programs come back through winget, the package manager of Windows.

mod install;
mod list;
mod outcome;
mod programs;

pub use install::install_programs;
pub use list::{Listed, list_programs};
pub use outcome::{InstallOutcome, InstallProgress};
pub use programs::{ProgramChoice, ProgramsReport, SavedPrograms};

use std::path::Path;
use std::process::Command;

use crate::process::hidden_command;

/// The only catalogue in use. Programs from the Store need an account.
const SOURCE: [&str; 3] = ["--source", "winget", "--disable-interactivity"];

fn command(winget: &Path, args: &[&str]) -> Command {
    let mut command = hidden_command(winget);
    command.args(args);
    command.args(SOURCE);
    command
}
