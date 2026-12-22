use serde::{Deserialize, Serialize};

use crate::system::InstalledApp;

/// Parts of Windows that programs bring along.
const COMPONENTS: [&str; 11] = [
    "Microsoft.AppInstaller",
    "Microsoft.DirectX",
    "Microsoft.DotNet.AspNetCore",
    "Microsoft.DotNet.DesktopRuntime",
    "Microsoft.DotNet.Native",
    "Microsoft.DotNet.Runtime",
    "Microsoft.EdgeWebView2Runtime",
    "Microsoft.UI.Xaml",
    "Microsoft.VCLibs",
    "Microsoft.VCRedist",
    "Microsoft.WindowsAppRuntime",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    /// Its name in the catalogue, such as `Mozilla.Firefox`.
    pub id: String,
    /// Its name on the PC.
    pub name: String,
}

impl Program {
    fn is_component(&self) -> bool {
        COMPONENTS.iter().any(|part| self.id.starts_with(part))
    }
}

/// What a copy knows about the programs of a PC.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedPrograms {
    pub programs: Vec<Program>,
    /// Names of programs that the catalogue does not have.
    pub by_hand: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramChoice {
    pub id: String,
    pub name: String,
    pub is_component: bool,
    pub is_installed: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramsReport {
    pub programs: Vec<ProgramChoice>,
    pub by_hand: Vec<String>,
    pub has_winget: bool,
}

/// The name goes to a program as an argument, and a copy could come from anywhere.
pub fn is_valid_id(id: &str) -> bool {
    let is_allowed = |letter: char| letter.is_ascii_alphanumeric() || "._+-".contains(letter);
    id.contains('.') && id.chars().all(is_allowed) && id.starts_with(|first: char| first.is_ascii_alphanumeric())
}

impl SavedPrograms {
    /// Nothing if the file is damaged.
    pub fn read(content: &[u8]) -> Option<Self> {
        let mut saved: Self = serde_json::from_slice(content).ok()?;
        saved.programs.retain(|program| is_valid_id(&program.id));
        Some(saved)
    }

    /// `apps` are the programs of this PC. Only the very same name counts, so nothing gets left out by mistake.
    pub fn compare(&self, apps: &[InstalledApp], has_winget: bool) -> ProgramsReport {
        let is_installed = |name: &str| apps.iter().any(|app| app.name.trim() == name);
        let to_choice = |program: &Program| ProgramChoice {
            is_component: program.is_component(),
            is_installed: is_installed(&program.name),
            id: program.id.clone(),
            name: program.name.clone(),
        };
        ProgramsReport {
            programs: self.programs.iter().map(to_choice).collect(),
            by_hand: self.by_hand.iter().filter(|name| !is_installed(name)).cloned().collect(),
            has_winget,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_cannot_slip_in_other_arguments() {
        for id in ["Mozilla.Firefox", "Notepad++.Notepad++", "Microsoft.VCRedist.2015+.x64", "7zip.7zip", "a-b.c_d"] {
            assert!(is_valid_id(id), "{id}");
        }
        for id in
            ["", "-h.x", "--manifest", "A.B --override", "A.B&calc", "A.B\"", "A.%PATH%", "Firefox", ".A", r"\\a.b\c"]
        {
            assert!(!is_valid_id(id), "{id}");
        }
        let content = br#"{"programs":[{"id":"--manifest=x.y","name":"One"},{"id":"A.B","name":"Two"}],"byHand":[]}"#;
        assert_eq!(SavedPrograms::read(content).unwrap().programs.len(), 1);
        assert_eq!(SavedPrograms::read(b"{ damaged"), None);
    }
}
