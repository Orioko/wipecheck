//! A cloud folder is only as safe as the last upload.

#[path = "common/scan_all.rs"]
mod scan_all;
#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::path::{Path, PathBuf};

use scan_all::scan_all;
use two_pcs::{TwoPcs, list, put};
use wipecheck_core::cloud::UploadMarks;
use wipecheck_core::model::Fate;
use wipecheck_core::system::{NamedPath, SystemInfo};
use wipecheck_core::{Finding, Message};

fn find_in(system: &SystemInfo, folder: &Path) -> Vec<Finding> {
    let mut found = scan_all(system).findings;
    found.retain(|found| found.item.path == folder.to_string_lossy());
    found
}

fn cloud(system: &SystemInfo) -> PathBuf {
    system.cloud_roots[0].path.clone()
}

#[test]
fn a_file_that_is_not_uploaded_is_lost() {
    let pcs = TwoPcs::new();
    let found = find_in(&pcs.old, &cloud(&pcs.old));
    let [whole, waiting] = found.as_slice() else { panic!("{found:?}") };
    assert_eq!(whole.item.fate, Fate::Cloud);
    assert_eq!(whole.item.reason, Message::CloudFolder { cloud: "OneDrive".into() });
    assert!(!whole.item.can_copy);

    assert_eq!(waiting.item.fate, Fate::Lost);
    assert_eq!(waiting.item.reason, Message::WaitingUploads { count: 1, cloud: "OneDrive".into() });
    assert_eq!(waiting.item.size_bytes, Some(60_000));

    pcs.save(&[waiting]);
    pcs.put_back(false);
    assert_eq!(list(&cloud(&pcs.new).join("Invoices")), [cloud(&pcs.new).join(r"Invoices\december.pdf")]);
}

#[test]
fn nothing_waits_when_all_is_uploaded() {
    let mut pcs = TwoPcs::new();
    pcs.old.uploads = UploadMarks::Waiting(Vec::new());
    let found = find_in(&pcs.old, &cloud(&pcs.old));
    let [whole] = found.as_slice() else { panic!("{found:?}") };
    assert_eq!(whole.item.fate, Fate::Cloud);
    assert_eq!(whole.item.reason, Message::UploadsDone { cloud: "OneDrive".into() });
}

#[test]
fn a_cloud_that_marks_nothing_is_left_to_the_user() {
    let mut pcs = TwoPcs::new();
    let root = cloud(&pcs.old);
    let unknown = |system: &SystemInfo, name: &str| {
        let found = find_in(system, &root);
        let [whole] = found.as_slice() else { panic!("{found:?}") };
        assert_eq!(whole.item.fate, Fate::Cloud);
        assert_eq!(whole.item.reason, Message::CloudFolder { cloud: name.into() });
    };
    pcs.old.uploads = UploadMarks::Windows;
    unknown(&pcs.old, "OneDrive");
    pcs.old.cloud_roots = vec![NamedPath::new("Dropbox", root.clone())];
    unknown(&pcs.old, "Dropbox");
}

#[test]
fn before_the_first_upload_every_file_waits() {
    let mut pcs = TwoPcs::new();
    let files = list(&cloud(&pcs.old).join("Invoices"));
    pcs.old.uploads = UploadMarks::Waiting(list(&cloud(&pcs.old)));
    let found = find_in(&pcs.old, &cloud(&pcs.old));
    let [_, waiting] = found.as_slice() else { panic!("{found:?}") };
    let Message::WaitingUploads { count, .. } = waiting.item.reason else { panic!("{waiting:?}") };
    assert!(count >= files.len() as u64);
    assert_eq!(waiting.item.fate, Fate::Lost);
}

#[test]
fn an_empty_cloud_folder_is_not_listed() {
    let mut pcs = TwoPcs::new();
    let folder = pcs.root.path().join("Dropbox");
    put(&folder.join(r"Photos\desktop.ini"), "");
    pcs.old.cloud_roots.push(NamedPath::new("Dropbox", folder.clone()));
    assert!(find_in(&pcs.old, &folder).is_empty());

    let gone = pcs.root.path().join("Gone");
    pcs.old.cloud_roots.push(NamedPath::new("Dropbox", gone.clone()));
    assert!(find_in(&pcs.old, &gone).is_empty());

    put(&folder.join(r"Work\plan.txt"), "text");
    assert_eq!(find_in(&pcs.old, &folder).len(), 1);
}
