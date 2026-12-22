use std::path::Path;
use std::process::Command;

use super::program::find_program;
use crate::browsers::Browser;
use crate::finding::Finding;
use crate::message::Message;
use crate::mozilla::MozillaApp;

const FIREFOX_SYNC_PAGE: &str = "about:preferences#sync";

/// The address of the settings page that the finding needs, if this browser is known to have one.
pub fn browser_page(finding: &Finding) -> Option<&'static str> {
    let profile = Path::new(&finding.item.path);
    let wants_sync = finding.item.manual_step == Some(Message::CheckSyncHint);
    match Browser::of_profile(profile) {
        Some((browser, _)) if wants_sync => browser.sync_page,
        Some((browser, _)) => browser.passwords_page,
        None => (wants_sync && MozillaApp::of_profile(profile).is_some()).then_some(FIREFOX_SYNC_PAGE),
    }
}

/// Opens the browser or the mail program with the profile of the finding.
pub fn open_browser(finding: &Finding) -> Result<(), Message> {
    let profile = Path::new(&finding.item.path);
    if let Some((browser, data_folder)) = Browser::of_profile(profile) {
        let mut command = Command::new(find_program(browser.name, browser.program)?);
        command.arg(format!("--user-data-dir={}", data_folder.display()));
        if let Some(name) = profile.file_name().filter(|_| profile != data_folder) {
            command.arg(format!("--profile-directory={}", name.to_string_lossy()));
        }
        command.spawn()?;
        return Ok(());
    }
    let app = MozillaApp::of_profile(profile).ok_or(Message::NothingSelected)?;
    Command::new(find_program(app.name, app.program)?).arg("-profile").arg(profile).spawn()?;
    Ok(())
}
