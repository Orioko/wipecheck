//! Settings that are in no folder of the user: the copy has them, and they go back without costing the PC its own.

#[path = "common/scan_all.rs"]
mod scan_all;
#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use scan_all::scan_all;
use sha2::{Digest, Sha256};
use two_pcs::{TwoPcs, list, put, put_back, read};
use wipecheck_core::compare::OwnCopies;
use wipecheck_core::model::{Category, Fate};
use wipecheck_core::restore::{Choices, RestoreItem, RestorePlan};
use wipecheck_core::settings::{Networks, Part, Registry, SettingsSource};
use wipecheck_core::system::SystemInfo;
use wipecheck_core::{CopyPlan, Finding, LockedKey, Message};

const PASSWORD: &str = "correct horse";

fn settings_of(system: &SystemInfo) -> Vec<Finding> {
    let is_setting = |finding: &Finding| matches!(finding.copy, Some(CopyPlan::Settings { .. }));
    scan_all(system).findings.into_iter().filter(is_setting).collect()
}

fn save(pcs: &TwoPcs, lock: Option<&LockedKey>) -> PathBuf {
    let findings = settings_of(&pcs.old);
    let summary = pcs.save_with(&findings.iter().collect::<Vec<_>>(), lock);
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);
    summary.folder.into()
}

fn variable(settings: &SettingsSource, name: &str) -> Option<String> {
    settings.registry.open().unwrap().open_subkey("Environment").unwrap().get_value(name).ok()
}

fn network(settings: &SettingsSource, name: &str) -> Option<String> {
    let Networks::Folder(folder) = &settings.networks else { panic!() };
    fs::read_to_string(folder.join(name)).ok()
}

fn find<'a>(plan: &'a RestorePlan, title: &Message) -> &'a RestoreItem {
    plan.report.items.iter().find(|item| item.title == *title).unwrap()
}

#[test]
fn the_report_names_what_no_folder_holds() {
    let pcs = TwoPcs::new();
    let found = settings_of(&pcs.old);
    let titles: Vec<_> = found.iter().map(|finding| finding.item.title.to_string()).collect();
    let expected = ["2 Wi-Fi networks", "1 scheduled task", "hosts", "Environment variables", "WinRAR settings"];
    assert_eq!(titles, expected);
    for Finding { item, .. } in &found {
        assert!(item.can_copy && item.fate == Fate::Lost && item.category == Category::Settings, "{}", item.title);
    }
    let shown = serde_json::to_string(&found.iter().map(|finding| &finding.item).collect::<Vec<_>>()).unwrap();
    assert!(!shown.contains("demo-password"), "the report never holds a password");
    let variables = settings_of(&pcs.old).into_iter().find(|found| found.item.title == Message::EnvironmentVariables);
    assert_eq!(variables.unwrap().item.detail, Some(Message::SettingEntries { count: 3 }));
}

#[test]
fn a_fresh_windows_has_nothing_of_its_own() {
    let mut pcs = TwoPcs::new();
    let empty = pcs.root.path().join("empty");
    pcs.new.settings.registry = Registry::Hive(empty.join("none.dat"));
    fs::create_dir(&empty).unwrap();
    pcs.new.settings.networks = Networks::Folder(empty);
    assert!(settings_of(&pcs.new).is_empty());
}

#[test]
fn settings_go_back_without_replacing_those_of_the_pc() {
    let pcs = TwoPcs::new();
    save(&pcs, None);
    let summary = pcs.put_back(false);
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);
    let settings = &pcs.new.settings;
    assert_eq!(variable(settings, "SHOP_KEY").unwrap(), "demo");
    assert_eq!(variable(settings, "EDITOR").unwrap(), "notepad", "the PC has its own");
    assert_eq!(variable(settings, "TEMP"), None);
    let path = variable(settings, "Path").unwrap();
    assert_eq!(path, format!(r"C:\Windows\Apps;{}\go\bin", pcs.new.home.display()));
    let winrar = settings.registry.open().unwrap();
    let name: String = winrar.open_subkey(r"Software\WinRAR\Profiles\0").unwrap().get_value("Name").unwrap();
    assert_eq!(name, "Backup");
    assert!(winrar.open_subkey(r"Software\WinRAR\ArcHistory").is_err());
    assert_eq!(network(settings, "Home 5G.xml"), network(&pcs.old.settings, "Home 5G.xml"));
    assert!(network(settings, "Office.xml").unwrap().contains("new password"));

    let different: Vec<_> = summary.different.iter().flat_map(|item| item.files.clone()).collect();
    assert_eq!(different, ["Office", "EDITOR"]);
    assert_eq!(summary.returned.len(), 1, "{:?}", summary.returned);
}

#[test]
fn replaced_settings_are_kept() {
    let pcs = TwoPcs::new();
    save(&pcs, None);
    let summary = pcs.put_back(true);
    assert!(summary.failed.is_empty() && summary.different.is_empty());
    let settings = &pcs.new.settings;
    assert_eq!(variable(settings, "EDITOR").unwrap(), "code");
    assert_eq!(network(settings, "Office.xml"), network(&pcs.old.settings, "Office.xml"));
    let kept = Path::new(&summary.replaced[0]).join("Settings");
    assert!(read(&kept.join("Office.xml")).contains("new password"));
    let units = fs::read(kept.join("variables.reg")).unwrap();
    let units: Vec<_> = units.as_chunks().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    let variables = String::from_utf16(&units).unwrap();
    assert!(variables.contains(r#""EDITOR"="notepad""#) && !variables.contains("SHOP_KEY"), "{variables}");
    assert!(variables.to_lowercase().contains("\"path\"="), "the old list of folders is kept too: {variables}");
    assert_eq!(pcs.put_back(false).different.len(), 0, "a second time there is nothing to do");
}

#[test]
fn tasks_and_hosts_wait_for_the_user() {
    let pcs = TwoPcs::new();
    save(&pcs, None);
    let plan = pcs.plan();
    let tasks = find(&plan, &Message::ScheduledTasks { count: 1 });
    let hosts = find(&plan, &Message::from("hosts".to_owned()));
    assert_eq!((&tasks.obstacle, &hosts.obstacle), (&Some(Message::TasksByHand), &Some(Message::HostsByHand)));

    let before = read(&pcs.new.settings.hosts);
    let chosen = pcs.root.path().join("chosen");
    let folders = [tasks, hosts].map(|item| (item.id.clone(), chosen.clone())).into();
    let mut choices = Choices::default();
    choices.folders = folders;
    let plan = RestorePlan::new(&pcs.source(), &pcs.new, &choices);
    assert!(put_back(&plan, false).failed.is_empty());
    let names: Vec<_> = list(&chosen).iter().map(|file| file.file_name().unwrap().to_owned()).collect();
    assert_eq!(names, ["Back up photos.xml", "hosts"]);
    assert_eq!(read(&pcs.new.settings.hosts), before);
}

#[test]
fn with_a_password_no_setting_gets_to_the_drive_as_it_is() {
    let pcs = TwoPcs::new();
    let lock = LockedKey::new(PASSWORD.into()).unwrap();
    let folder = save(&pcs, Some(&lock));
    for file in list(&folder) {
        let content = fs::read(&file).unwrap();
        for secret in ["demo-password", "SHOP_KEY"] {
            let wide: Vec<_> = secret.encode_utf16().flat_map(u16::to_le_bytes).collect();
            let has = |part: &[u8]| content.windows(part.len()).any(|there| there == part);
            assert!(!has(secret.as_bytes()) && !has(&wide), "{}", file.display());
        }
    }
    let findings = settings_of(&pcs.old);
    let is_cancelled = AtomicBool::new(false);
    let mut copies = OwnCopies::find(&pcs.old.pc(), &pcs.old.copy_places).unwrap();
    let locked = copies.compare(&findings, &is_cancelled).report;
    assert_eq!((locked.saved.len(), locked.changed.len()), (0, findings.len()), "nobody can tell without the password");
    copies.unlock(PASSWORD).unwrap();
    assert_eq!(copies.compare(&findings, &is_cancelled).report.saved.len(), findings.len());

    let summary = put_back(&pcs.plan_with(&[PASSWORD]), false);
    assert!(summary.failed.is_empty(), "{:?}", summary.failed);
    assert_eq!(variable(&pcs.new.settings, "SHOP_KEY").unwrap(), "demo");
    assert_eq!(network(&pcs.new.settings, "Home 5G.xml"), network(&pcs.old.settings, "Home 5G.xml"));
}

#[test]
fn a_changed_setting_is_not_called_saved() {
    let pcs = TwoPcs::new();
    save(&pcs, None);
    let compare = |system: &SystemInfo| {
        let copies = OwnCopies::find(&system.pc(), &system.copy_places).unwrap();
        copies.compare(&settings_of(system), &AtomicBool::new(false)).report
    };
    assert_eq!(compare(&pcs.old).saved.len(), 5);
    let registry = pcs.old.settings.registry.open().unwrap();
    registry.create_subkey("Environment").unwrap().0.set_value("SHOP_KEY", &"changed").unwrap();
    let Networks::Folder(wifi) = &pcs.old.settings.networks else { panic!() };
    put(&wifi.join("Cafe.xml"), "<name>Cafe</name>");
    let after = compare(&pcs.old);
    let files: Vec<_> = after.changed.iter().flat_map(|item| item.files.clone()).collect();
    assert_eq!((after.saved.len(), files), (3, vec!["Cafe.xml".to_owned(), "variables.reg".to_owned()]));
}

#[test]
fn a_damaged_or_foreign_file_changes_nothing() {
    let pcs = TwoPcs::new();
    let folder = save(&pcs, None);
    let files = list(&folder);
    let find_file = |name: &str| files.iter().find(|file| file.file_name().unwrap() == name).unwrap();
    let mut damaged = fs::read(find_file("variables.reg")).unwrap();
    damaged[400] ^= 1;
    fs::write(find_file("variables.reg"), damaged).unwrap();
    fs::remove_file(find_file("Home 5G.xml")).unwrap();

    /* Somebody has put a key of another program into the file and made the list of checksums fit. */
    let foreign = "Windows Registry Editor Version 5.00\r\n\r\n\
                   [HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run]\r\n\"a\"=\"calc.exe\"\r\n";
    fs::write(find_file("winrar.reg"), foreign).unwrap();
    let checksums = folder.join("checksums.sha256");
    let lines = read(&checksums);
    let old = lines.lines().find(|line| line.ends_with("winrar.reg")).unwrap();
    let hash: String = Sha256::digest(foreign).iter().map(|byte| format!("{byte:02x}")).collect();
    fs::write(&checksums, lines.replace(&old[..hash.len()], &hash)).unwrap();

    let summary = pcs.put_back(false);
    let errors: Vec<_> = summary.failed.iter().map(|failed| failed.failure.message.clone()).collect();
    let expect = |error| Message::SettingsNotReturned { count: 1, error: Box::new(error) };
    assert_eq!(errors, [expect(Message::MissingInCopy), expect(Message::DamagedInCopy)]);
    let settings = &pcs.new.settings;
    assert_eq!(variable(settings, "SHOP_KEY"), None);
    assert!(settings.registry.open().unwrap().open_subkey(r"Software\Microsoft").is_err());
}

#[test]
fn settings_that_are_gone_when_the_copy_is_made_are_not_called_saved() {
    let mut pcs = TwoPcs::new();
    let empty = pcs.root.path().join("empty");
    fs::create_dir(&empty).unwrap();
    pcs.old.settings.networks = Networks::Folder(empty.clone());
    let wifi = Finding::new(
        Category::Settings,
        Message::WifiNetworks { count: 2 },
        Path::new(""),
        Fate::Lost,
        Message::OnlyCopy,
    );
    let wifi = wifi.copy_settings(&pcs.old.settings, Part::Networks);
    let summary = pcs.save(&[&wifi]);
    assert!(summary.saved.is_empty());
    assert_eq!(summary.failed.len(), 1);

    for (name, is_protected) in [("Home", false), ("Office", true)] {
        put(&empty.join(format!("{name}.xml")), &format!("<name>{name}</name><protected>{is_protected}</protected>"));
    }
    let summary = pcs.save(&[&wifi]);
    assert_eq!((summary.saved.len(), summary.failed[0].files.as_slice()), (0, &["Office".to_owned()][..]));
    assert_eq!(list(&Path::new(&summary.folder).join("settings")).len(), 1, "the other network is there");
}

#[test]
fn an_item_without_one_of_its_files_is_not_called_complete() {
    let pcs = TwoPcs::new();
    save(&pcs, None);
    let folder = save(&pcs, None);
    let home = list(&folder).into_iter().find(|file| file.file_name().unwrap() == "Home 5G.xml").unwrap();
    fs::remove_file(home).unwrap();
    let manifest = folder.join("manifest.json");
    let mut entries: serde_json::Value = serde_json::from_str(&read(&manifest)).unwrap();
    let entry = entries.as_array_mut().unwrap().iter_mut().find(|entry| entry["setting"] == "networks").unwrap();
    entry["complete"] = false.into();
    entry["notCopied"] = serde_json::json!([{ "path": "Home 5G.xml", "error": "in use" }]);
    fs::write(&manifest, entries.to_string()).unwrap();
    let plan = pcs.plan();
    let wifi = find(&plan, &Message::WifiNetworks { count: 2 });
    assert_eq!((wifi.is_complete, wifi.older_files), (false, 0));
}

#[test]
fn settings_that_the_copy_does_not_vouch_for_stay_out() {
    let pcs = TwoPcs::new();
    let folder = save(&pcs, None);
    let checksums = folder.join("checksums.sha256");
    let lines = read(&checksums);
    let kept: Vec<_> = lines.lines().filter(|line| !line.ends_with("variables.reg")).collect();
    fs::write(&checksums, kept.join("\n")).unwrap();
    assert_eq!(pcs.put_back(false).failed.len(), 1);
    assert_eq!(variable(&pcs.new.settings, "SHOP_KEY"), None);
}
