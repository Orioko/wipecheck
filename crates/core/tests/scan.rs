use std::collections::HashSet;
use std::sync::LazyLock;

use tempfile::TempDir;
use wipecheck_core::model::{Category, Fate, ReportItem, ScanReport};
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::{SkippedFolders, scan};

static REPORT: LazyLock<ScanReport> = LazyLock::new(|| {
    let root = TempDir::new().unwrap();
    let system = create_sandbox(root.path()).unwrap();
    scan(&system, &SkippedFolders::default(), &|_| {}).report
});

fn find(category: Category, title: &str) -> &'static ReportItem {
    let item = REPORT.items.iter().find(|item| item.category == category && item.title.to_string() == title);
    item.unwrap_or_else(|| panic!("{category:?} / {title} is missing"))
}

#[test]
fn unpushed_uncommitted_and_remote_less_repositories_are_at_risk() {
    let shop = find(Category::Code, "shop-api");
    assert_eq!(shop.fate, Fate::Lost);
    assert_eq!(shop.reason.to_string(), "2 unpushed commits");
    assert!(shop.detail.as_ref().unwrap().to_string().contains("data/"));
    assert!(find(Category::Code, "notes-app").reason.to_string().contains("uncommitted file"));
    assert!(find(Category::Code, "tiny-game").reason.to_string().contains("only copy"));
}

#[test]
fn a_fully_pushed_repository_can_be_cloned_again() {
    assert_eq!(find(Category::Code, "landing-page").fate, Fate::Redownload);
}

#[test]
fn secrets_are_found_and_marked_as_sensitive() {
    for title in ["SSH key", "shop-api", "notes-app", "passwords.kdbx"] {
        let secret = find(Category::Secrets, title);
        assert!(secret.sensitive, "{title}");
        assert_eq!(secret.fate, Fate::Lost, "{title}");
    }
}

#[test]
fn cloud_folders_and_signed_in_browsers_are_not_lost() {
    assert_eq!(find(Category::Files, "Pictures").fate, Fate::Cloud);
    assert_eq!(find(Category::Browsers, "Edge").fate, Fate::Cloud);
    assert_eq!(find(Category::Browsers, "Chrome").fate, Fate::Lost);
}

#[test]
fn folders_leave_out_items_that_are_listed_on_their_own() {
    assert_eq!(find(Category::Games, "Skyrim").size_bytes, Some(1_300_000));
    assert_eq!(find(Category::Files, "Documents").size_bytes, Some(4_000));
    assert!(!REPORT.items.iter().any(|item| item.title.to_string() == "projects"));
    assert_eq!(REPORT.items.iter().filter(|item| item.title.to_string() == "Second Brain").count(), 1);
}

#[test]
fn ids_are_unique_and_every_check_succeeds() {
    let ids: HashSet<_> = REPORT.items.iter().map(|item| &item.id).collect();
    assert_eq!(ids.len(), REPORT.items.len());
    assert!(REPORT.problems.is_empty(), "{:?}", REPORT.problems);
}

#[test]
fn the_interface_gets_the_field_names_it_expects() {
    let json = serde_json::to_value(&*REPORT).unwrap();
    for field in ["createdAt", "durationMs", "systemDrive", "problems"] {
        assert!(json.get(field).is_some(), "{field}");
    }
    let item = &json["items"][0];
    for field in ["titleIsPrivate", "manualStep", "sizeBytes", "canCopy"] {
        assert!(item.get(field).is_some(), "{field}");
    }
    assert!(item.get("copy").is_none());
}
