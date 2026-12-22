use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::Deserialize;
use tempfile::tempdir;

use super::command;
use super::programs::{Program, SavedPrograms, is_valid_id};
use crate::process::run_until;

/// Usually it takes two seconds, but the first call downloads the catalogue.
const LONGEST_WAIT: Duration = Duration::from_secs(60);
/// Several versions of them are on a PC at once, and the catalogue knows only one of each.
const COMPONENTS: [&str; 4] =
    ["Microsoft .NET ", "Microsoft ASP.NET ", "Microsoft Visual C++ ", "Microsoft Windows Desktop Runtime "];

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Export {
    sources: Vec<Source>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Source {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Package {
    package_identifier: String,
}

/// The programs of this PC as the catalogue names them.
pub struct Listed {
    pub saved: SavedPrograms,
    /// The list in the format of winget, which works without this program: `winget import`.
    pub export: Vec<u8>,
}

fn read_ids(export: &[u8]) -> Option<BTreeSet<String>> {
    let export: Export = serde_json::from_slice(export).ok()?;
    let packages = export.sources.into_iter().flat_map(|source| source.packages);
    Some(packages.map(|package| package.package_identifier).filter(|id| is_valid_id(id)).collect())
}

/// Some names have a space in them that does not break the line.
fn clean(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The columns have other titles in every language, but the name always stands before the ID.
fn read_names<'a>(table: &str, ids: &'a BTreeSet<String>) -> Vec<(String, &'a str)> {
    let read_line = |line: &str| {
        let is_known = |word: &&str| ids.contains(*word);
        let id = line.split_whitespace().skip(1).find(is_known)?;
        let (name, _) = line.split_once(&format!(" {id} "))?;
        Some((clean(name), ids.get(id)?.as_str()))
    };
    table.lines().filter_map(read_line).collect()
}

/// The apps that a name in the table can mean. A long name ends with `…` there, and several apps can begin like that.
fn find_apps<'a>(name: &str, names: &[(String, &str)], apps: &'a BTreeSet<String>) -> Vec<&'a String> {
    let Some(start) = name.strip_suffix('…') else { return apps.get(name).into_iter().collect() };
    let has_own_line = |app: &str| names.iter().any(|(name, _)| name == app);
    let begins_like_that = |app: &&String| !start.is_empty() && app.starts_with(start) && !has_own_line(app);
    apps.iter().filter(begins_like_that).collect()
}

/// If nobody can tell which of several apps is in the catalogue, all of them are in the list for the hand as well.
fn sort_out(ids: &BTreeSet<String>, names: &[(String, &str)], apps: &[String]) -> SavedPrograms {
    let apps: BTreeSet<_> = apps.iter().map(|app| clean(app)).filter(|app| !app.is_empty()).collect();
    let mut by_id = BTreeMap::new();
    let mut listed = BTreeSet::new();
    for (name, id) in names {
        let found = find_apps(name, names, &apps);
        let full = match found.as_slice() {
            [] => name.as_str(),
            [only] => only,
            _ => id,
        };
        by_id.entry(*id).or_insert_with(|| full.to_owned());
        if found.len() <= names.iter().filter(|(other, _)| other == name).count() {
            listed.extend(found);
        }
    }
    let to_program =
        |id: &String| Program { name: by_id.get(id.as_str()).cloned().unwrap_or_else(|| id.clone()), id: id.clone() };
    let is_component = |app: &String| COMPONENTS.iter().any(|part| app.starts_with(part));
    let mut programs: Vec<_> = ids.iter().map(to_program).collect();
    programs.sort_by_key(|program| program.name.to_lowercase());
    let by_hand = apps.iter().filter(|app| !listed.contains(app) && !is_component(app)).cloned().collect();
    SavedPrograms { programs, by_hand }
}

/// Nothing if winget does not answer. `apps` are the names that Windows shows.
pub fn list_programs(winget: &Path, apps: &[String], is_cancelled: &dyn Fn() -> bool) -> io::Result<Option<Listed>> {
    let started = Instant::now();
    let is_over = || is_cancelled() || started.elapsed() > LONGEST_WAIT;
    let folder = tempdir()?;
    let file = folder.path().join("winget.json");
    run_until(&mut command(winget, &["export", "--output", &file.to_string_lossy()]), &is_over)?;
    let export = fs::read(&file)?;
    let Some(ids) = read_ids(&export) else { return Ok(None) };
    let table = run_until(&mut command(winget, &["list"]), &is_over)?.stdout;
    let table = String::from_utf8_lossy(&table);
    let saved = sort_out(&ids, &read_names(&table, &ids), apps);
    Ok((!is_over()).then_some(Listed { saved, export }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "\
Имя                          ИД                      Версия   Доступно
-----------------------------------------------------------------------
Mozilla Firefox (x64 ru)     Mozilla.Firefox         150.0    151.0
Python 3.13.5 (64-bit)       Python.Python.3.13      3.13.5
A program with a very long…  Long.Name               1.0
Visual Studio Build\u{a0}Tools    Microsoft.BuildTools    17
";

    #[test]
    fn every_program_is_either_in_the_catalogue_or_in_the_list_for_the_hand() {
        let ids = ["Long.Name", "Microsoft.BuildTools", "Mozilla.Firefox", "Python.Python.3.13", "Un.Named"];
        let ids: BTreeSet<_> = ids.map(str::to_owned).into();
        let apps = [
            "Mozilla Firefox (x64 ru)",
            "Python 3.13.5 (64-bit)",
            "Python 3.14.1 (64-bit)",
            "A program with a very long name",
            "Visual Studio Build\u{a0}Tools",
            "Microsoft Visual C++ 2013 Redistributable (x64) - 12.0.40664",
            "Mozilla",
            " ",
        ];
        let saved = sort_out(&ids, &read_names(TABLE, &ids), &apps.map(str::to_owned));
        let programs: Vec<_> =
            saved.programs.iter().map(|program| (program.name.as_str(), program.id.as_str())).collect();
        let expected = [
            ("A program with a very long name", "Long.Name"),
            ("Mozilla Firefox (x64 ru)", "Mozilla.Firefox"),
            ("Python 3.13.5 (64-bit)", "Python.Python.3.13"),
            ("Un.Named", "Un.Named"),
            ("Visual Studio Build Tools", "Microsoft.BuildTools"),
        ];
        assert_eq!(programs, expected);
        assert_eq!(saved.by_hand, ["Mozilla", "Python 3.14.1 (64-bit)"]);
    }

    /// Returns the names of the programs and the list for the hand.
    fn sort_long(lines: &[(&str, &str)], apps: &[&str]) -> (Vec<String>, Vec<String>) {
        let table: String = lines.iter().map(|(name, id)| format!("{name}  {id}  1.0\n")).collect();
        let ids: BTreeSet<_> = lines.iter().map(|(_, id)| (*id).to_owned()).collect();
        let apps: Vec<_> = apps.iter().map(|app| (*app).to_owned()).collect();
        let saved = sort_out(&ids, &read_names(&table, &ids), &apps);
        (saved.programs.into_iter().map(|program| program.name).collect(), saved.by_hand)
    }

    #[test]
    fn a_program_with_a_similar_long_name_does_not_get_lost() {
        let apps = ["Contoso Studio 2019", "Contoso Studio 2022"];
        let one_line = sort_long(&[("Contoso Studio…", "Contoso.Studio")], &apps);
        assert_eq!(one_line, (vec!["Contoso.Studio".to_owned()], apps.map(str::to_owned).to_vec()));
        let both = sort_long(&[("Contoso Studio…", "Contoso.A"), ("Contoso Studio…", "Contoso.B")], &apps);
        assert_eq!(both, (vec!["Contoso.A".to_owned(), "Contoso.B".to_owned()], Vec::new()));
        let other_has_a_line = sort_long(&[("Contoso Studio…", "Contoso.A"), (apps[1], "Contoso.B")], &apps);
        assert_eq!(other_has_a_line, (apps.map(str::to_owned).to_vec(), Vec::new()));
    }
}
