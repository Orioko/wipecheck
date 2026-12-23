use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Local};

use crate::files::measure::FolderSize;
use crate::message::Message;
use crate::model::{Category, Fate, ReportItem};
use crate::settings::{Part, SettingsSource};

#[derive(Clone, Debug)]
pub struct ProgramList {
    /// With versions, for people.
    pub text: String,
    pub names: Vec<String>,
    pub winget: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub enum CopyPlan {
    Paths { root: PathBuf, paths: Vec<PathBuf>, exclude: Vec<PathBuf> },
    Programs(ProgramList),
    Settings { source: SettingsSource, part: Part },
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub item: ReportItem,
    pub copy: Option<CopyPlan>,
}

impl Finding {
    pub fn new(category: Category, title: impl Into<Message>, path: &Path, fate: Fate, reason: Message) -> Self {
        let title = title.into();
        let path = path.to_string_lossy().into_owned();
        let mut hasher = DefaultHasher::new();
        (category, &path, &title).hash(&mut hasher);
        let item = ReportItem {
            id: format!("{:016x}", hasher.finish()),
            category,
            title,
            title_is_private: false,
            path,
            fate,
            reason,
            detail: None,
            manual_step: None,
            size_bytes: None,
            changed_at: None,
            sensitive: false,
            can_copy: false,
        };
        Self { item, copy: None }
    }

    /// Files and folders that this finding lists in full, so wider checks can leave them out.
    pub fn listed_paths(&self) -> Vec<PathBuf> {
        match &self.copy {
            Some(CopyPlan::Paths { paths, .. }) => paths.clone(),
            Some(CopyPlan::Programs(_) | CopyPlan::Settings { .. }) => Vec::new(),
            None if self.item.path.is_empty() => Vec::new(),
            None => vec![PathBuf::from(&self.item.path)],
        }
    }

    pub fn title(mut self, title: String) -> Self {
        self.item.title = title.into();
        self
    }

    pub fn private_title(mut self) -> Self {
        self.item.title_is_private = true;
        self
    }

    pub fn detail(mut self, detail: Option<Message>) -> Self {
        self.item.detail = detail;
        self
    }

    pub fn manual_step(mut self, step: Option<Message>) -> Self {
        self.item.manual_step = step;
        self
    }

    pub fn size(mut self, bytes: Option<u64>) -> Self {
        self.item.size_bytes = bytes;
        self
    }

    pub fn changed(mut self, time: Option<SystemTime>) -> Self {
        self.item.changed_at = time.map(|time| DateTime::<Local>::from(time).format("%Y-%m-%dT%H:%M:%S").to_string());
        self
    }

    pub fn measured(self, size: &FolderSize) -> Self {
        self.size(Some(size.bytes)).changed(size.changed)
    }

    pub fn sensitive(mut self, is_sensitive: bool) -> Self {
        self.item.sensitive = is_sensitive;
        self
    }

    fn copy(mut self, plan: CopyPlan) -> Self {
        self.item.can_copy = true;
        self.copy = Some(plan);
        self
    }

    pub fn copy_folder(self, path: &Path, exclude: Vec<PathBuf>) -> Self {
        self.copy_paths(path, vec![path.to_owned()], exclude)
    }

    pub fn copy_files(self, root: &Path, files: Vec<PathBuf>) -> Self {
        self.copy_paths(root, files, Vec::new())
    }

    pub fn copy_paths(self, root: &Path, paths: Vec<PathBuf>, exclude: Vec<PathBuf>) -> Self {
        self.copy(CopyPlan::Paths { root: root.to_owned(), paths, exclude })
    }

    pub fn copy_settings(self, source: &SettingsSource, part: Part) -> Self {
        self.copy(CopyPlan::Settings { source: source.clone(), part })
    }

    pub fn copy_programs(self, programs: ProgramList) -> Self {
        self.copy(CopyPlan::Programs(programs))
    }
}
