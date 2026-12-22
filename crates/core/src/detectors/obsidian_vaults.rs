use std::path::{self, Path, PathBuf};

use crate::context::ScanContext;
use crate::files::measure::measure_folder;
use crate::files::paths::{base_name, is_same_path};
use crate::files::probe::read_json;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::Category;

fn list_vaults(roaming: &Path) -> Vec<PathBuf> {
    let config = read_json(&roaming.join("obsidian").join("obsidian.json"));
    let Some(vaults) = config.as_ref().and_then(|config| config["vaults"].as_object()) else { return Vec::new() };
    vaults.values().filter_map(|vault| path::absolute(vault["path"].as_str()?).ok()).collect()
}

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let is_repo = |vault: &PathBuf| context.tree.repos.iter().any(|repo| is_same_path(&repo.path, vault));
    let to_finding = |vault: PathBuf| {
        let size = measure_folder(&vault, &[]).ok()?;
        let is_local = context.cloud_of(&vault).is_none();
        let reason = context.describe_place(Message::ObsidianVault, &vault);
        let finding = Finding::new(Category::Notes, base_name(&vault), &vault, context.fate_of(&vault), reason);
        Some(
            finding
                .private_title()
                .manual_step(is_local.then_some(Message::ObsidianSyncHint))
                .size(Some(size.bytes))
                .copy_folder(&vault, Vec::new()),
        )
    };
    let vaults = list_vaults(&context.system.roaming);
    vaults.into_iter().filter(|vault| !is_repo(vault)).filter_map(to_finding).collect()
}
