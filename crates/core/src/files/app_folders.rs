//! Folders in `AppData` that hold nothing of the user. Names are in small letters.

/// Windows and its parts fill these, or programs are installed in them.
const SERVICE: [&str; 46] = [
    "amd",
    "amd_common",
    "application data",
    "ati",
    "cef",
    "comgr",
    "comms",
    "connecteddevicesplatform",
    "crashdumps",
    "crashreportclient",
    "d3dscache",
    "dbg",
    "dev.wipecheck.desktop",
    "diagnostics",
    "downloaded installations",
    "elevateddiagnostics",
    "google",
    "history",
    "iconcache",
    "intel",
    "microsoft",
    "microsoft sdks",
    "mozilla",
    "nvidia",
    "nvidia corporation",
    "onedrive",
    "package cache",
    "packagemanagement",
    "packages",
    "peerdistrepub",
    "placeholdertilelogofolder",
    "platformprocess",
    "programs",
    "publishers",
    "sentry",
    "speech",
    "squirreltemp",
    "temp",
    "temporary internet files",
    "toastnotificationmanagercompat",
    "unisdk",
    "vivox",
    "visual studio setup",
    "wercrashdumps",
    "windows",
    "wsl",
];

/// Tools download these again.
const TOOLS: [&str; 24] = [
    "deno",
    "electron",
    "electron-builder",
    "fontconfig",
    "go",
    "go-build",
    "goimports",
    "gopls",
    "gtk-3.0",
    "kotlin",
    "matplotlib",
    "ms-playwright",
    "ms-playwright-go",
    "node",
    "node-gyp",
    "npm",
    "nuget",
    "pip",
    "pnpm",
    "pnpm-state",
    "typescript",
    "uv",
    "vitest",
    "yarn",
];

/// Everything else in `AppData\Local\Microsoft` belongs to Windows and Office.
const APPS_OF_MICROSOFT: [&str; 5] = ["onenote", "outlook", "powertoys", "windows live mail", "windows terminal"];

/// Parts of `AppData\Roaming\Microsoft` that belong to Windows, or that the next Windows cannot read.
const SERVICE_OF_MICROSOFT: [&str; 14] = [
    "credentials",
    "crypto",
    "document building blocks",
    "installer",
    "internet explorer",
    "office",
    "protect",
    "speech",
    "spelling",
    "systemcertificates",
    "uproof",
    "vault",
    "visualstudio",
    "windows",
];

/// Programs made with a browser inside have most of these. Logs are not here, because some of them are conversations.
const CACHES: [&str; 23] = [
    ".sentry-native",
    "blob_storage",
    "browsermetrics",
    "cache",
    "cacheddata",
    "cachedextensionvsixs",
    "caches",
    "cachestorage",
    "code cache",
    "crash reports",
    "crashes",
    "crashpad",
    "dawncache",
    "dawngraphitecache",
    "dawnwebgpucache",
    "gpucache",
    "graphitedawncache",
    "grshadercache",
    "sentry",
    "shadercache",
    "temp",
    "tmp",
    "webcache",
];

/// These two of Microsoft hold work of the user.
const STORE_APPS_OF_MICROSOFT: [&str; 2] = ["microsoft.minecraft", "microsoft.windowsnotepad"];
const STORE_VENDORS: [&str; 6] = [
    "advancedmicrodevicesinc",
    "appup.intelgraphics",
    "microsoft",
    "nvidiacorp.",
    "realteksemiconductorcorp.",
    "windows.",
];
/// The end of every package name stands for its publisher.
const PUBLISHER_LENGTH: usize = 13;

fn has(list: &[&str], name: &str) -> bool {
    list.contains(&name.to_lowercase().as_str())
}

fn is_named_as_cache(name: &str) -> bool {
    let name = name.to_lowercase();
    ["cache", "-updater", "_updater"].iter().any(|ending| name.ends_with(ending))
}

pub fn is_service_folder(name: &str) -> bool {
    has(&SERVICE, name) || has(&TOOLS, name) || is_named_as_cache(name)
}

pub fn is_service_of_microsoft(name: &str) -> bool {
    has(&SERVICE_OF_MICROSOFT, name)
}

pub fn is_local_service_of_microsoft(name: &str) -> bool {
    !has(&APPS_OF_MICROSOFT, name)
}

pub fn is_cache(name: &str) -> bool {
    has(&CACHES, name) || is_named_as_cache(name)
}

/// Parts of Windows, drivers and apps that come with them.
pub fn is_service_package(package: &str) -> bool {
    let is_one_of = |list: &[&str]| list.iter().any(|start| package.to_lowercase().starts_with(start));
    is_one_of(&STORE_VENDORS) && !is_one_of(&STORE_APPS_OF_MICROSOFT)
}

/// The name of an app by the folder of its package, such as `5319275A.WhatsAppDesktop_cv1g1gvanyjgm`.
pub fn store_app_name(package: &str) -> Option<&str> {
    let (name, publisher) = package.rsplit_once('_')?;
    if publisher.len() != PUBLISHER_LENGTH {
        return None;
    }
    let is_number = |part: &str| part.starts_with(|first: char| first.is_ascii_digit());
    Some(name.split_once('.').filter(|(start, _)| is_number(start)).map_or(name, |(_, rest)| rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_are_told_from_windows_and_its_tools() {
        assert!(["Temp", "npm-cache", "obsidian-updater", "CrashDumps"].into_iter().all(is_service_folder));
        assert!(!["Telegram Desktop", "Blender Foundation", "Apple Computer"].into_iter().any(is_service_folder));
        assert!(is_service_of_microsoft("Crypto") && !is_service_of_microsoft("Signatures"));
        assert!(is_cache("GPUCache") && !is_cache("tdata"));
    }

    #[test]
    fn store_apps_have_a_readable_name() {
        for (package, name) in [
            ("5319275A.WhatsAppDesktop_cv1g1gvanyjgm", Some("WhatsAppDesktop")),
            ("LocalSend.App_jmy6vbphemg6y", Some("LocalSend.App")),
            ("Microsoft.WindowsNotepad_8wekyb3d8bbwe", Some("Microsoft.WindowsNotepad")),
            ("cr.sb.cdm283255e4a4a6f784bb70279aca6b7a983491a51f", None),
        ] {
            assert_eq!(store_app_name(package), name);
        }
        assert!(["Microsoft.BingWeather_x", "MicrosoftWindows.Client.CBS_x"].into_iter().all(is_service_package));
        assert!(!["Microsoft.MinecraftUWP_x", "LocalSend.App_x"].into_iter().any(is_service_package));
    }
}
