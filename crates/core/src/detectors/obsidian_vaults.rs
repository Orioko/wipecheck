use std::path::{self, Path, PathBuf};

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::paths::{base_name, is_same_path};
use crate::files::probe::read_json;
use crate::finding::Finding;
use crate::model::Category;

const SYNC_HINT: &str = "Using Obsidian Sync? Check that this vault is connected to it.";

fn list_vaults(roaming: &Path) -> Vec<PathBuf> {
    let config = read_json(&roaming.join("obsidian").join("obsidian.json"));
    let Some(vaults) = config.as_ref().and_then(|config| config["vaults"].as_object()) else { return Vec::new() };
    vaults.values().filter_map(|vault| path::absolute(vault["path"].as_str()?).ok()).collect()
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let is_repo = |vault: &PathBuf| context.tree.repos.iter().any(|repo| is_same_path(&repo.path, vault));
    let to_finding = |vault: PathBuf| {
        let size = measure_folder(&vault, &[]).ok()?;
        let cloud = context.cloud_of(&vault);
        let reason = match cloud {
            Some(cloud) => format!("Obsidian vault in {cloud}"),
            None => "Obsidian vault, not in a cloud folder or git".to_owned(),
        };
        let finding = Finding::new(Category::Notes, base_name(&vault), &vault, context.fate_of(&vault), reason);
        Some(
            finding
                .private_title()
                .manual_step(cloud.is_none().then_some(SYNC_HINT))
                .size(Some(size.bytes))
                .copy_folder(&vault, Vec::new()),
        )
    };
    let vaults = list_vaults(&context.system.roaming);
    vaults.into_iter().filter(|vault| !is_repo(vault)).filter_map(to_finding).collect()
}
