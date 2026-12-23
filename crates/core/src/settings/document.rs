use std::io;

use crate::backup::to_file_name;
use crate::model::FailedFile;

/// A file of the copy that is written from memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub name: String,
    pub content: Vec<u8>,
}

/// The settings as they are now. With something in `failed` they are not complete.
#[derive(Debug, Default)]
pub struct ReadSettings {
    pub documents: Vec<Document>,
    pub failed: Vec<FailedFile>,
}

impl From<Vec<Document>> for ReadSettings {
    fn from(documents: Vec<Document>) -> Self {
        Self { documents, failed: Vec::new() }
    }
}

impl ReadSettings {
    pub fn count(&self) -> usize {
        self.documents.len() + self.failed.len()
    }

    /// Adds an XML file for every setting. One that cannot be read must not take the others with it.
    pub fn add(&mut self, name: &str, content: io::Result<Vec<u8>>) {
        match content {
            Ok(content) => self.documents.push(Document { name: self.name_file(name), content }),
            Err(error) => self.failed.push(FailedFile { path: name.to_owned(), error: (&error).into() }),
        }
    }

    /// Two names can differ only in characters that a file cannot have.
    fn name_file(&self, name: &str) -> String {
        let plain = to_file_name(name);
        let plain = if plain.is_empty() { "_" } else { &plain };
        let taken: Vec<_> = self.documents.iter().map(|document| document.name.to_lowercase()).collect();
        let numbered = (2..).map(|number| format!("{plain} {number}.xml"));
        let mut names = [format!("{plain}.xml")].into_iter().chain(numbered);
        names.find(|file| !taken.contains(&file.to_lowercase())).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

    use super::*;

    #[test]
    fn names_that_no_file_can_have_do_not_collide() {
        let mut settings = ReadSettings::default();
        for name in ["home", "home?", "HOME*", "Дом", "дом", "??"] {
            settings.add(name, Ok(Vec::new()));
        }
        let names: Vec<_> = settings.documents.iter().map(|document| document.name.as_str()).collect();
        assert_eq!(names, ["home.xml", "home 2.xml", "HOME 3.xml", "Дом.xml", "дом 2.xml", "_.xml"]);
    }

    #[test]
    fn one_that_cannot_be_read_does_not_hide_the_others() {
        let mut settings = ReadSettings::default();
        settings.add("office", Err(ErrorKind::PermissionDenied.into()));
        settings.add("home", Ok(Vec::new()));
        assert_eq!((settings.count(), settings.documents.len()), (2, 1));
        assert_eq!(settings.failed[0].path, "office");
    }
}
