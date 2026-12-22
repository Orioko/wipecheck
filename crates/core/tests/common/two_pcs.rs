#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use tempfile::TempDir;
use wipecheck_core::backup::create_backup;
use wipecheck_core::model::{BackupSummary, Category, Fate};
use wipecheck_core::restore::{Choices, RestorePlan, RestoreSummary, Source, locate_sources, restore};
use wipecheck_core::sandbox::{create_fresh_pc, create_sandbox};
use wipecheck_core::system::SystemInfo;
use wipecheck_core::{Finding, LockedKey, Message};

/// A PC before and after Windows was installed again, and a drive with the copies.
pub struct TwoPcs {
    pub root: TempDir,
    pub old: SystemInfo,
    pub new: SystemInfo,
}

pub fn put(file: &Path, content: &str) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, content).unwrap();
}

pub fn read(file: &Path) -> String {
    fs::read_to_string(file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

pub fn folder(category: Category, path: &Path) -> Finding {
    let title = path.file_name().unwrap().to_string_lossy().into_owned();
    Finding::new(category, title, path, Fate::Lost, Message::OnlyCopy).copy_folder(path, Vec::new())
}

/// Every file in a folder, also in the folders inside.
pub fn list(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else { return Vec::new() };
    let paths = entries.map(|entry| entry.unwrap().path());
    let mut files: Vec<_> = paths.flat_map(|path| if path.is_dir() { list(&path) } else { vec![path] }).collect();
    files.sort();
    files
}

impl TwoPcs {
    pub fn new() -> Self {
        let root = TempDir::new().unwrap();
        let old = create_sandbox(root.path()).unwrap();
        let new = create_fresh_pc(root.path()).unwrap();
        Self { root, old, new }
    }

    pub fn copies(&self) -> PathBuf {
        self.root.path().join("backup")
    }

    pub fn save(&self, findings: &[&Finding]) -> BackupSummary {
        self.save_with(findings, None)
    }

    pub fn save_with(&self, findings: &[&Finding], lock: Option<&LockedKey>) -> BackupSummary {
        let destination = self.copies();
        let is_cancelled = AtomicBool::new(false);
        create_backup(findings, &self.old.pc(), &destination.to_string_lossy(), lock, &is_cancelled, &|_| {}).unwrap()
    }

    pub fn source(&self) -> Source {
        let [source] = locate_sources(&self.copies()).try_into().unwrap();
        source
    }

    pub fn plan(&self) -> RestorePlan {
        RestorePlan::new(&self.source(), &self.new, &Choices::default())
    }

    /// Opens the copies with every password that fits one of them.
    pub fn plan_with(&self, passwords: &[&str]) -> RestorePlan {
        let source = self.source();
        let mut choices = Choices::default();
        for password in passwords {
            choices.unlock(&source, (*password).to_owned()).unwrap();
        }
        RestorePlan::new(&source, &self.new, &choices)
    }

    pub fn put_back(&self, replaces: bool) -> RestoreSummary {
        put_back(&self.plan(), replaces)
    }
}

pub fn put_back(plan: &RestorePlan, replaces: bool) -> RestoreSummary {
    let ids: Vec<_> = plan.report.items.iter().map(|item| item.id.clone()).collect();
    restore(plan, &ids, replaces, &AtomicBool::new(false), &|_| {}).unwrap()
}
