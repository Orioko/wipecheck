use std::io;
use std::path::Path;

use super::put;
use crate::settings::{Networks, Registry, SettingsSource, Tasks};

const HOSTS: &str = "# Sample file\r\n127.0.0.1 localhost\r\n";

fn describe(root: &Path, name: &str) -> SettingsSource {
    let folder = root.join(name);
    SettingsSource {
        registry: Registry::Hive(folder.join("registry.dat")),
        networks: Networks::Folder(folder.join("wifi")),
        tasks: Tasks::Folder(folder.join("tasks")),
        hosts: folder.join("hosts"),
    }
}

fn set(settings: &SettingsSource, path: &str, values: &[(&str, &str)]) -> io::Result<()> {
    let (key, _) = settings.registry.open()?.create_subkey(path)?;
    values.iter().try_for_each(|(name, value)| key.set_value(name, value))
}

fn describe_network(name: &str, password: &str) -> String {
    format!(
        "<?xml version=\"1.0\"?>\r\n<WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\">\
         <name>{name}</name><keyMaterial>{password}</keyMaterial></WLANProfile>\r\n"
    )
}

pub fn create_old_settings(root: &Path) -> io::Result<SettingsSource> {
    let settings = describe(root, "old-settings");
    if !settings.hosts.exists() {
        put(settings.hosts.clone(), format!("{HOSTS}192.168.0.20 nas\r\n127.0.0.1 shop.local\r\n"))?;
        let home = root.join("home");
        let path = format!(r"C:\Windows\Apps;{}\go\bin", home.display());
        set(&settings, "Environment", &[("Path", &path), ("EDITOR", "code"), ("SHOP_KEY", "demo"), ("TEMP", "old")])?;
        set(&settings, r"Software\WinRAR\Profiles\0", &[("Name", "Backup")])?;
        set(&settings, r"Software\WinRAR\ArcHistory", &[("0", "secret.rar")])?;
        for (name, password) in [("Home 5G", "demo-password"), ("Office", "demo-password-2")] {
            put(root.join(format!(r"old-settings\wifi\{name}.xml")), describe_network(name, password))?;
        }
        put(root.join(r"old-settings\tasks\Back up photos.xml"), "<Task></Task>")?;
    }
    Ok(settings)
}

pub fn create_new_settings(root: &Path) -> io::Result<SettingsSource> {
    let settings = describe(root, "new-settings");
    if !settings.hosts.exists() {
        put(settings.hosts.clone(), HOSTS)?;
        set(&settings, "Environment", &[("Path", r"C:\Windows\Apps"), ("EDITOR", "notepad")])?;
        put(root.join(r"new-settings\wifi\Office.xml"), describe_network("Office", "new password"))?;
    }
    Ok(settings)
}
