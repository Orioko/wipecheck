use std::path::Path;
use std::thread;
use std::time::Duration;

use crate::finding::Finding;
use crate::message::Message;
use crate::mozilla::{MozillaApp, is_profile_open};
use crate::process::hidden_command;

const CHECKS: u32 = 40;
const PAUSE: Duration = Duration::from_millis(250);

/// Asks the app to close, like the cross in its window does. It is never killed, so it can still save its work.
pub fn close_app(finding: &Finding) -> Result<(), Message> {
    let profile = Path::new(&finding.item.path);
    let app = MozillaApp::of_profile(profile).ok_or(Message::NothingSelected)?;
    hidden_command("taskkill.exe").args(["/IM", app.program]).output()?;
    for _ in 0..CHECKS {
        if !is_profile_open(profile) {
            return Ok(());
        }
        thread::sleep(PAUSE);
    }
    Err(Message::AppStillOpen { app: app.name.into() })
}
