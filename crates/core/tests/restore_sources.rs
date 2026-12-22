//! Which copies are found and which of them belong together.

#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use tempfile::TempDir;
use two_pcs::{TwoPcs, folder, put, read};
use wipecheck_core::Message;
use wipecheck_core::model::Category;
use wipecheck_core::restore::locate_sources;

fn save_keys(pcs: &TwoPcs) -> String {
    pcs.save(&[&folder(Category::Secrets, &pcs.old.home.join(".ssh"))]).folder
}

/// Makes a copy by hand. Without the name of a PC it looks like one of the first versions.
fn write_copy(copy: &Path, pc: Option<Value>, user: &str, name: &str) {
    let home = format!(r"C:\Users\{user}");
    let saved_in = format!(r"files\{name}");
    put(&copy.join(&saved_in).join("a.txt"), "saved");
    let entry =
        json!({ "title": name, "originalPath": format!(r"{home}\{name}"), "savedIn": saved_in, "complete": true });
    put(&copy.join("manifest.json"), &Value::from([entry]).to_string());
    if let Some(mut pc) = pc {
        pc["folders"] = json!([{ "name": "Home", "path": home }]);
        put(&copy.join("pc.json"), &pc.to_string());
    }
}

#[test]
fn copies_of_the_first_versions_join_the_later_ones_of_the_same_pc() {
    let root = TempDir::new().unwrap();
    let copy = |day: u32| root.path().join(format!("wipecheck-2026-12-{day}-10-00-00"));
    write_copy(&copy(10), None, "sam", "Desktop");
    write_copy(&copy(11), Some(json!({ "name": "LAPTOP" })), "sam", "Documents");
    write_copy(&copy(12), None, "olga", "Desktop");
    let sizes = || {
        let mut sizes: Vec<_> = locate_sources(root.path()).iter().map(|source| source.copies.len()).collect();
        sizes.sort_unstable();
        sizes
    };
    assert_eq!(sizes(), [1, 2]);
    write_copy(&copy(13), Some(json!({ "name": "DESKTOP" })), "sam", "Documents");
    assert_eq!(sizes(), [1, 1, 1, 1], "nobody knows which of the two PCs the first copy belongs to");
}

#[test]
fn a_copy_of_the_new_windows_does_not_hide_the_old_one() {
    let root = TempDir::new().unwrap();
    for (day, installed_at) in [(10, 1), (11, 1), (20, 2)] {
        let copy = root.path().join(format!("wipecheck-2026-12-{day}-10-00-00"));
        write_copy(&copy, Some(json!({ "name": "LAPTOP", "installedAt": installed_at })), "sam", "Documents");
    }
    let sources = locate_sources(root.path());
    let found: Vec<_> = sources.iter().map(|source| source.describe(Some(2))).collect();
    let about: Vec<_> = found.iter().map(|copy| (copy.created_at.as_str(), copy.is_from_other_windows)).collect();
    assert_eq!(about, [("2026-12-20T10:00:00", false), ("2026-12-11T10:00:00", true)]);
    assert_ne!(sources[0].id(), sources[1].id());
}

#[test]
fn a_damaged_item_does_not_hide_the_others() {
    let pcs = TwoPcs::new();
    let desktop = folder(Category::Files, &pcs.old.home.join("Desktop"));
    let keys = folder(Category::Secrets, &pcs.old.home.join(".ssh"));
    let copy = pcs.save(&[&keys, &desktop]).folder;
    let manifest = Path::new(&copy).join("manifest.json");
    let mut entries: Vec<Value> = serde_json::from_str(&read(&manifest)).unwrap();
    entries[1].as_object_mut().unwrap().remove("originalPath");
    fs::write(&manifest, Value::from(entries).to_string()).unwrap();
    let report = pcs.plan().report;
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.absent, [Message::from("Desktop".to_owned())]);
}

#[test]
fn a_list_saved_by_an_editor_can_be_read() {
    let pcs = TwoPcs::new();
    let manifest = Path::new(&save_keys(&pcs)).join("manifest.json");
    fs::write(&manifest, format!("\u{feff}{}", read(&manifest))).unwrap();
    assert_eq!(locate_sources(&pcs.copies()).len(), 1);
}

#[test]
fn a_list_of_something_else_is_not_a_copy() {
    let root = TempDir::new().unwrap();
    for (index, content) in ["", "[]", "null", "[{}]", "[1, 2]", r#"{ "name": "extension" }"#].iter().enumerate() {
        put(&root.path().join(index.to_string()).join("manifest.json"), content);
    }
    assert!(locate_sources(root.path()).is_empty());
}

#[test]
fn a_copy_knows_whether_windows_is_another_one_now() {
    let pcs = TwoPcs::new();
    let copy = save_keys(&pcs);
    let is_other = |installed_at| locate_sources(&pcs.copies())[0].describe(installed_at).is_from_other_windows;
    assert!(!is_other(pcs.old.installed_at));
    assert!(is_other(pcs.new.installed_at));
    fs::remove_file(Path::new(&copy).join("pc.json")).unwrap();
    assert!(!is_other(pcs.new.installed_at), "a copy of the first versions does not say it");
}
