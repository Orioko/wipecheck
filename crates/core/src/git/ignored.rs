use crate::files::skipped::is_regenerable;
use crate::tree::{is_env_file, is_key_file};

const TOOL_FOLDERS: [&str; 4] = [".husky", ".idea", ".vs", ".godot"];

const BUILD_FOLDERS: [&str; 25] = [
    ".angular",
    ".astro",
    ".cache",
    ".dart_tool",
    ".expo",
    ".mypy_cache",
    ".nyc_output",
    ".output",
    ".ruff_cache",
    ".svelte-kit",
    ".tox",
    ".vite",
    ".webpack",
    "bin",
    "build",
    "coverage",
    "dist",
    "lib",
    "logs",
    "obj",
    "out",
    "playwright-report",
    "storybook-static",
    "target",
    "test-results",
];

const BUILD_FILES: [&str; 6] =
    [".ds_store", ".eslintcache", "next-env.d.ts", "package-lock.json", "thumbs.db", "yarn.lock"];

const BUILD_EXTENSIONS: [&str; 6] = [".class", ".log", ".o", ".pyc", ".pyd", ".tsbuildinfo"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IgnoredFiles {
    pub data: Vec<String>,
    pub builds: Vec<String>,
}

fn is_build(folders: &str, file: &str) -> bool {
    let file = file.to_lowercase();
    folders.split('/').any(|folder| BUILD_FOLDERS.contains(&folder.to_lowercase().as_str()))
        || folders.ends_with(".egg-info")
        || BUILD_FILES.contains(&file.as_str())
        || BUILD_EXTENSIONS.iter().any(|extension| file.ends_with(extension))
}

fn is_listed_elsewhere(folders: &str, file: &str) -> bool {
    let is_skipped = |folder: &str| is_regenerable(folder) || TOOL_FOLDERS.contains(&folder);
    folders.split('/').any(is_skipped) || is_env_file(file) || is_key_file(file)
}

/// Takes the output of `git ls-files --ignored --directory -z`, where folders end with a slash.
pub fn sort_ignored(output: &str) -> IgnoredFiles {
    let mut ignored = IgnoredFiles::default();
    for entry in output.split('\0').filter(|entry| !entry.is_empty()) {
        let (folders, file) = entry.rsplit_once('/').unwrap_or(("", entry));
        if is_listed_elsewhere(folders, file) {
            continue;
        }
        let list = if is_build(folders, file) { &mut ignored.builds } else { &mut ignored.data };
        list.push(entry.to_owned());
    }
    ignored
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_is_kept_apart_from_what_can_be_rebuilt() {
        let output = "node_modules/\0data/\0web/node_modules/\0.idea/a.xml\0.env\0app.pfx\0db.sqlite\0";
        let ignored = sort_ignored(output);
        assert_eq!(ignored.data, ["data/", "db.sqlite"]);
        assert!(ignored.builds.is_empty());
    }

    #[test]
    fn build_output_is_named_but_not_called_data() {
        let ignored = sort_ignored("apps/web/Dist/\0yarn-error.log\0config.json\0tool.egg-info/\0");
        assert_eq!(ignored.builds, ["apps/web/Dist/", "yarn-error.log", "tool.egg-info/"]);
        assert_eq!(ignored.data, ["config.json"]);
    }
}
