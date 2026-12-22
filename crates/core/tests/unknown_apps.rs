//! Programs that no list knows must not be left out in silence.

#[path = "common/scan_all.rs"]
mod scan_all;
#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::path::{Path, PathBuf};
use std::process::Command;

use scan_all::scan_all;
use two_pcs::{TwoPcs, list, put, read};
use wipecheck_core::Finding;
use wipecheck_core::model::{Category, Fate};
use wipecheck_core::system::InstalledApp;

fn find_unknown(pcs: &TwoPcs) -> Vec<Finding> {
    scan_all(&pcs.old).findings.into_iter().filter(|found| found.item.fate == Fate::Unknown).collect()
}

fn find(pcs: &TwoPcs, title: &str) -> Option<Finding> {
    find_unknown(pcs).into_iter().find(|found| found.item.title.to_string() == title)
}

#[test]
fn what_another_check_has_listed_is_not_repeated() {
    let titles: Vec<_> = find_unknown(&TwoPcs::new()).iter().map(|found| found.item.title.to_string()).collect();
    assert_eq!(titles, ["Blender Foundation", "obsidian", "Telegram Desktop", "WhatsAppDesktop"]);
}

#[test]
fn work_of_the_user_in_folders_of_big_vendors_is_listed() {
    let pcs = TwoPcs::new();
    for file in [
        r"Roaming\Apple Computer\MobileSync\Backup\phone\Manifest.db",
        r"Roaming\Google\AndroidStudio2026.1\options\editor.xml",
        r"Roaming\Microsoft\Templates\Letter.dotx",
        r"Local\Microsoft\Outlook\archive.pst",
        r"Local\Microsoft\Windows\cache",
    ] {
        put(&pcs.old.local.with_file_name(file), "demo");
    }
    for title in ["Apple Computer", "AndroidStudio2026.1", "Templates", "Outlook"] {
        assert!(find(&pcs, title).is_some(), "{title} is missing");
    }
    assert!(find(&pcs, "Windows").is_none() && find(&pcs, "Google").is_none());
}

#[test]
fn both_folders_of_a_program_come_back_without_caches() {
    let pcs = TwoPcs::new();
    let old = [
        (&pcs.old.roaming, r"Studio\project"),
        (&pcs.old.local, r"studio\Saves\one"),
        (&pcs.old.local, r"studio\Cache\x"),
    ];
    for (folder, file) in old {
        put(&folder.join(file), "demo");
    }
    let found = find(&pcs, "Studio").unwrap();
    assert_eq!((found.item.category, found.item.size_bytes), (Category::Settings, Some(8)));
    assert!(found.item.can_copy && found.item.changed_at.is_some());

    pcs.save(&[&found, &find(&pcs, "Telegram Desktop").unwrap()]);
    assert_eq!(pcs.put_back(false).returned.len(), 2);
    assert_eq!(read(&pcs.new.roaming.join(r"Studio\project")), "demo");
    assert_eq!(list(&pcs.new.local.join("studio")), [pcs.new.local.join(r"studio\Saves\one")]);
    assert!(pcs.new.roaming.join(r"Telegram Desktop\tdata\key_datas").is_file());
}

#[test]
fn data_next_to_the_program_itself_is_listed() {
    let mut pcs = TwoPcs::new();
    let app = |folder: PathBuf| InstalledApp { name: "App".into(), version: String::new(), folder: Some(folder) };
    let (chat, music) = (pcs.old.roaming.join("Chat"), pcs.old.local.join("Music"));
    for file in
        [chat.join("chat.exe"), chat.join(r"data\messages"), music.join(r"bin\music.exe"), music.join("list.m3u")]
    {
        put(&file, "demo");
    }
    pcs.old.apps = vec![app(chat), app(music.join("bin"))];
    assert_eq!(find(&pcs, "Chat").unwrap().item.size_bytes, Some(8));
    assert_eq!(find(&pcs, "Music").unwrap().item.size_bytes, Some(4), "a program in a folder of its own is left out");
}

#[test]
fn a_program_without_data_is_not_listed() {
    let pcs = TwoPcs::new();
    for file in [r"Player\Update.exe", r"Player\app-1.2.0\player.exe", r"Player\packages\player.nupkg"] {
        put(&pcs.old.local.join(file), "demo");
    }
    assert_eq!(find(&pcs, "Player").unwrap().item.size_bytes, Some(4), "only the installer itself is left");
    put(&pcs.old.local.join(r"Tool\Cache\x"), "demo");
    assert!(find(&pcs, "Tool").is_none());
}

#[test]
fn the_rest_of_a_program_is_listed_next_to_what_is_known_of_it() {
    let pcs = TwoPcs::new();
    for file in [
        r"obs-studio\basic\scenes\one.json",
        r"obs-studio\global.ini",
        r"Code\Backups\unsaved.txt",
        r".minecraft\saves\world\level.dat",
        r".minecraft\screenshots\castle.png",
    ] {
        put(&pcs.old.roaming.join(file), "demo");
    }
    assert_eq!(find(&pcs, "obs-studio").unwrap().item.size_bytes, Some(4), "the scenes have an item of their own");
    assert!(find(&pcs, "Code").is_some());
    assert_eq!(find(&pcs, ".minecraft").unwrap().item.size_bytes, Some(4), "the screenshot, but not the world");
}

#[test]
fn conversations_in_logs_are_not_taken_for_a_cache() {
    let pcs = TwoPcs::new();
    put(&pcs.old.roaming.join(r"HexChat\logs\channel.log"), "demo");
    pcs.save(&[&find(&pcs, "HexChat").unwrap()]);
    pcs.put_back(false);
    assert!(pcs.new.roaming.join(r"HexChat\logs\channel.log").is_file());
}

#[test]
fn a_program_in_another_place_is_named_in_the_report() {
    let pcs = TwoPcs::new();
    let (link, target) = (pcs.old.roaming.join("Linked"), pcs.old.home.with_file_name("elsewhere"));
    put(&target.join("data"), "demo");
    let made = Command::new("cmd").args(["/c", "mklink", "/J"]).args([&link, &target]).output().unwrap();
    assert!(made.status.success());
    let problems = scan_all(&pcs.old).report.problems;
    assert!(problems.iter().any(|problem| Path::new(&problem.path) == link), "{problems:?}");
}

#[test]
fn a_game_is_listed_only_if_it_has_more_than_saves_and_logs() {
    let pcs = TwoPcs::new();
    for game in ["Quiet", "Replays"] {
        for file in [r"SaveGames\one.sav", r"Logs\game.log", r"Config\screen.ini", "Quiet_SM6.upipelinecache"] {
            put(&pcs.old.local.join(game).join("Saved").join(file), "demo");
        }
    }
    put(&pcs.old.local.join(r"Replays\Saved\Demos\match.replay"), "demo");
    assert!(find(&pcs, "Quiet").is_none());
    assert_eq!(find(&pcs, "Replays").unwrap().item.size_bytes, Some(16), "everything but the saves");
}
