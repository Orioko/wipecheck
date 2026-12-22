use std::collections::BTreeSet;
use std::path::Path;

use crate::context::ScanContext;
use crate::finding::{Finding, ProgramList};
use crate::message::Message;
use crate::model::{Category, Fate};

pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let apps = context.system.apps.iter();
    let names: BTreeSet<_> = apps.map(|app| format!("{} {}", app.name, app.version).trim().to_owned()).collect();
    if names.is_empty() {
        return Vec::new();
    }
    let mut text = names.iter().map(String::as_str).collect::<Vec<_>>().join("\r\n");
    text.push_str("\r\n");
    vec![
        Finding::new(
            Category::Apps,
            Message::InstalledPrograms { count: names.len() as u64 },
            Path::new(""),
            Fate::Redownload,
            Message::ReinstallPrograms,
        )
        .manual_step(Some(Message::LicencesHint))
        .copy_programs(ProgramList {
            text,
            names: context.system.apps.iter().map(|app| app.name.clone()).collect(),
            winget: context.system.winget.clone(),
        }),
    ]
}
