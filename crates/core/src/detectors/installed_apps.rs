use std::collections::BTreeSet;
use std::path::Path;

use crate::context::ScanContext;
use crate::finding::{CopyPlan, Finding};
use crate::model::{Category, Fate};
use crate::text::plural;

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let apps = context.system.apps.iter();
    let names: BTreeSet<_> = apps.map(|app| format!("{} {}", app.name, app.version).trim().to_owned()).collect();
    if names.is_empty() {
        return Vec::new();
    }
    let mut content = names.iter().map(String::as_str).collect::<Vec<_>>().join("\r\n");
    content.push_str("\r\n");
    vec![
        Finding::new(
            Category::Apps,
            plural(names.len() as u64, "installed program"),
            Path::new("Windows installed apps list"),
            Fate::Redownload,
            "Reinstall them. Save the list so you do not forget any",
        )
        .manual_step(Some("Deactivate paid licences that are tied to this PC."))
        .copy(CopyPlan::Text { file_name: "installed-programs.txt", content }),
    ]
}
