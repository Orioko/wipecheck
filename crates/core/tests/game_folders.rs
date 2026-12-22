//! Saves that lie in Steam or next to a game, where a scan sees nothing but downloads otherwise.

#[path = "common/scan_all.rs"]
mod scan_all;
#[path = "common/two_pcs.rs"]
mod two_pcs;

use std::fs;

use scan_all::scan_all;
use two_pcs::{TwoPcs, list, put, read};
use wipecheck_core::model::{Category, Fate};
use wipecheck_core::system::Steam;
use wipecheck_core::{Finding, Message};

fn list_games(pcs: &TwoPcs) -> Vec<Finding> {
    let findings = scan_all(&pcs.old).findings;
    findings.into_iter().filter(|finding| finding.item.category == Category::Games).collect()
}

fn find(pcs: &TwoPcs, place: &str) -> Finding {
    let is_it = |finding: &Finding| finding.item.path.ends_with(place);
    list_games(pcs).into_iter().find(is_it).unwrap_or_else(|| panic!("{place} is missing"))
}

#[test]
fn what_steam_keeps_only_here_would_be_lost() {
    let pcs = TwoPcs::new();
    let account = pcs.old.steam.as_ref().unwrap().folder.join(r"userdata\100");
    put(&account.join(r"70\remote\save.sav"), "demo");
    put(&account.join(r"80\remotecache.vdf"), "demo");
    put(&account.join(r"7\remote\sharedconfig.vdf"), "demo");
    put(&account.join(r"config\localconfig.vdf"), "demo");
    put(&account.join(r"gamerecordings\gamerecording.pb"), "demo");
    let expected = [
        (r"100\632470", Message::from("Disco Elysium".to_owned())),
        (r"100\70", Message::SteamGame { number: "70".into() }),
        (r"100\760", Message::SteamScreenshots),
    ];
    for (place, title) in expected {
        let item = find(&pcs, place).item;
        assert_eq!((item.title, item.fate, item.can_copy), (title, Fate::Lost, true), "{place}");
    }
    let of_steam = list_games(&pcs).into_iter().filter(|finding| finding.item.path.contains("userdata"));
    assert_eq!(of_steam.count(), 3);
    put(&account.join(r"gamerecordings\clips\one\video.mp4"), "demo");
    let recordings = find(&pcs, "gamerecordings");
    assert_eq!(recordings.item.title, Message::SteamRecordings);
    /* The list of the recordings goes with them. */
    let copy = pcs.save(&[&recordings]).folder;
    assert!(list(copy.as_ref()).iter().any(|file| file.ends_with("gamerecording.pb")));
}

#[test]
fn saves_next_to_a_game_are_found_on_every_shelf() {
    let mut pcs = TwoPcs::new();
    let drive = pcs.root.path().join("games-drive");
    let library = drive.join("SteamLibrary");
    let places = [
        pcs.old.program_folders[0].join(r"Old Game\Saves"),
        pcs.old.home.join(r"Epic Games\Shooter\Engine\Saved\SaveGames"),
        library.join(r"steamapps\common\Host\Host_Data\Save"),
    ];
    for place in &places {
        put(&place.join("one.sav"), "demo");
        put(&place.with_file_name("Textures").join("wood.png"), "demo");
    }
    let list = format!("\"path\" \"{}\"\n", library.to_string_lossy().replace('\\', r"\\"));
    put(&pcs.old.steam.as_ref().unwrap().folder.join(r"steamapps\libraryfolders.vdf"), &list);
    for (place, title) in places.iter().zip(["Old Game", "Shooter", "Host"]) {
        let item = find(&pcs, &place.to_string_lossy()).item;
        assert_eq!((item.title.to_string().as_str(), item.fate, item.size_bytes), (title, Fate::Lost, Some(4)));
    }
    let count = list_games(&pcs).len();
    pcs.old.program_folders.clear();
    assert_eq!(list_games(&pcs).len(), count - 1);
}

#[test]
fn saves_go_to_the_steam_of_the_new_pc_and_wait_until_it_is_there() {
    let mut pcs = TwoPcs::new();
    pcs.save(&[&find(&pcs, r"100\632470")]);
    assert_eq!(pcs.plan().report.items[0].obstacle, Some(Message::SteamMissing));

    let steam = pcs.root.path().join("New Steam");
    fs::create_dir(&steam).unwrap();
    pcs.new.steam = Some(Steam { folder: steam.clone(), ..Steam::default() });
    assert_eq!(pcs.put_back(false).returned.len(), 1);
    assert_eq!(read(&steam.join(r"userdata\100\632470\remotecache.vdf")), "demo\n");
    assert_eq!(fs::metadata(steam.join(r"userdata\100\632470\remote\save.ntwtf")).unwrap().len(), 620_000);
}
