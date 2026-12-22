//! Repositories of another Windows account. The only test here, because it changes the environment of Git.

#[path = "common/long_path.rs"]
mod long_path;
#[path = "common/scan_all.rs"]
mod scan_all;

use std::env;
use std::fs;

use long_path::long_path;
use scan_all::scan_all;
use tempfile::TempDir;
use wipecheck_core::actions::trust_repo;
use wipecheck_core::sandbox::create_sandbox;
use wipecheck_core::{Finding, Message};

fn untrusted(findings: &[Finding]) -> Vec<&Finding> {
    findings.iter().filter(|finding| finding.item.manual_step == Some(Message::TrustRepoHint)).collect()
}

#[test]
fn trusted_repositories_are_checked_on_the_next_scan() {
    let guard = TempDir::new().unwrap();
    let root = long_path(&guard);
    let system = create_sandbox(&root).unwrap();
    let config = root.join("git-config");
    fs::write(&config, "").unwrap();
    // The system settings of a build server can trust every folder.
    let system_config = root.join("system-git-config");
    fs::write(&system_config, "").unwrap();
    // SAFETY: no other thread runs yet.
    unsafe {
        env::set_var("GIT_CONFIG_GLOBAL", &config);
        env::set_var("GIT_CONFIG_SYSTEM", &system_config);
        env::set_var("GIT_TEST_ASSUME_DIFFERENT_OWNER", "1");
    }
    let check = || scan_all(&system).findings;

    let findings = check();
    let refused = untrusted(&findings);
    assert_eq!(refused.len(), 4);
    trust_repo(refused[0]);
    let trusted = &refused[0].item;

    let findings = check();
    assert_eq!(untrusted(&findings).len(), 3);
    let checked = findings.iter().find(|finding| finding.item.id == trusted.id).unwrap();
    assert_ne!(checked.item.reason, Message::RepoOfOtherAccount);
    assert_eq!(fs::read_to_string(config).unwrap(), "", "the settings of Git must stay as they are");
}
