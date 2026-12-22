use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::files::measure::{FolderSize, measure_folder, measure_paths};
use crate::files::paths::find_cloud;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Fate, Problem};
use crate::skip::SkippedFolders;
use crate::system::SystemInfo;
use crate::tree::TreeFindings;

pub struct ScanContext<'a> {
    pub system: &'a SystemInfo,
    pub tree: &'a TreeFindings,
    pub skipped: &'a SkippedFolders,
    pub claimed_paths: Vec<PathBuf>,
    /// Those of them that belong to browsers. The folder around a profile has nothing else worth keeping.
    pub browser_profiles: Vec<PathBuf>,
    pub problems: &'a Mutex<Vec<Problem>>,
    pub is_cancelled: &'a AtomicBool,
}

impl ScanContext<'_> {
    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }

    /// Leaves out what `exclude` names and what the user asked to skip, just as a copy does.
    pub fn measure_folder(&self, folder: &Path, exclude: &[PathBuf]) -> io::Result<FolderSize> {
        let exclude: Vec<_> = exclude.iter().chain(self.skipped.inside(folder)).cloned().collect();
        measure_folder(folder, &exclude, self.is_cancelled)
    }

    /// Says in the report what could not be read.
    pub fn measure_or_report(&self, folder: &Path, exclude: &[PathBuf]) -> Option<FolderSize> {
        let Ok(size) = self.measure_folder(folder, exclude) else {
            self.report_problem(folder, Message::FolderDenied);
            return None;
        };
        if size.unreadable > 0 {
            self.report_problem(folder, Message::UnreadableEntries { count: size.unreadable });
        }
        if size.links > 0 {
            self.report_problem(folder, Message::LinkedFolders { count: size.links });
        }
        Some(size)
    }

    pub fn measure_paths(&self, paths: &[PathBuf], exclude: &[PathBuf]) -> FolderSize {
        let skipped = paths.iter().flat_map(|path| self.skipped.inside(path));
        let exclude: Vec<_> = exclude.iter().chain(skipped).cloned().collect();
        measure_paths(paths, &exclude, self.is_cancelled)
    }

    pub fn cloud_of(&self, path: &Path) -> Option<&str> {
        find_cloud(path, &self.system.cloud_roots)
    }

    pub fn fate_of(&self, path: &Path) -> Fate {
        if self.cloud_of(path).is_some() { Fate::Cloud } else { Fate::Lost }
    }

    /// Adds to `what` whether a cloud folder covers the path.
    pub fn describe_place(&self, what: Message, path: &Path) -> Message {
        match self.cloud_of(path) {
            Some(cloud) => what.in_cloud(cloud),
            None => what.not_in_cloud(),
        }
    }

    pub fn report_problem(&self, path: &Path, message: Message) {
        let problem = Problem { path: path.to_string_lossy().into_owned(), message };
        self.problems.lock().unwrap_or_else(PoisonError::into_inner).push(problem);
    }
}

pub struct Detector {
    pub label: Message,
    pub detect: fn(&ScanContext) -> Vec<Finding>,
}
