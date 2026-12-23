use std::path::Path;

use crate::context::ScanContext;
use crate::finding::Finding;
use crate::message::Message;
use crate::model::{Category, Fate};
use crate::settings::{KNOWN_KEYS, Part, SettingsSource};

fn to_finding(part: Part, count: u64, settings: &SettingsSource) -> Finding {
    let nowhere = Path::new("");
    let (title, path, reason) = match part {
        Part::Networks => (Message::WifiNetworks { count }, nowhere, Message::HoldsWifiPasswords),
        Part::Tasks => (Message::ScheduledTasks { count }, nowhere, Message::HoldsTasks),
        Part::Hosts => (part.id().to_owned().into(), settings.hosts.as_path(), Message::HoldsAddresses { count }),
        Part::Keys(known) => (known.title.clone(), nowhere, known.reason.clone()),
    };
    let is_sensitive = match part {
        Part::Networks | Part::Tasks => true,
        Part::Hosts => false,
        Part::Keys(known) => known.sensitive,
    };
    let finding = Finding::new(Category::Settings, title, path, Fate::Lost, reason);
    let entries = matches!(part, Part::Keys(_)).then_some(Message::SettingEntries { count });
    finding.detail(entries).sensitive(is_sensitive).copy_settings(settings, part)
}

/// What Windows keeps in places that no folder of the user holds.
pub fn detect(context: &ScanContext) -> Vec<Finding> {
    let settings = &context.system.settings;
    let find = |part: Part| match settings.count(part) {
        Ok(0) => None,
        Ok(count) => Some(to_finding(part, count as u64, settings)),
        Err(error) => {
            context.report_problem(Path::new(&part.place(&settings.hosts)), Message::from(error));
            None
        }
    };
    let parts = [Part::Networks, Part::Tasks, Part::Hosts].into_iter().chain(KNOWN_KEYS.iter().map(Part::Keys));
    parts.filter_map(find).collect()
}
