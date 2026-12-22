use std::fs;
use std::path::{Path, PathBuf};

use super::file_name::to_file_name;
use crate::message::Message;

/// Puts a page next to the saved files that says where they belong. The interface writes it, because it has the wording
/// in the language of the user.
pub fn save_guide(folder: &Path, title: &str, page: &str) -> Result<PathBuf, Message> {
    let file = folder.join(format!("{}.html", to_file_name(title)));
    fs::write(&file, page)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_cannot_lead_out_of_the_folder() {
        let folder = tempfile::tempdir().unwrap();
        let file = save_guide(folder.path(), r"..\..\How? <to> return", "<p>demo</p>").unwrap();
        assert_eq!(file.parent(), Some(folder.path()));
        assert_eq!(fs::read_to_string(file).unwrap(), "<p>demo</p>");
    }
}
