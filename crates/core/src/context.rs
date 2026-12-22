use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::files::paths::find_cloud;
use crate::finding::Finding;
use crate::model::{Fate, Problem};
use crate::system::SystemInfo;
use crate::tree::TreeFindings;

pub struct ScanContext<'a> {
    pub system: &'a SystemInfo,
    pub tree: &'a TreeFindings,
    pub claimed_paths: Vec<PathBuf>,
    pub problems: &'a Mutex<Vec<Problem>>,
}

impl ScanContext<'_> {
    pub fn cloud_of(&self, path: &Path) -> Option<&str> {
        find_cloud(path, &self.system.cloud_roots)
    }

    pub fn fate_of(&self, path: &Path) -> Fate {
        if self.cloud_of(path).is_some() { Fate::Cloud } else { Fate::Lost }
    }

    pub fn report_problem(&self, path: &Path, message: impl Into<String>) {
        let problem = Problem { path: path.to_string_lossy().into_owned(), message: message.into() };
        self.problems.lock().unwrap_or_else(PoisonError::into_inner).push(problem);
    }
}

pub struct Detector {
    pub label: &'static str,
    pub detect: fn(&ScanContext) -> Vec<Finding>,
}
