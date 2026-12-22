//! A made-up Windows profile for tests, demos and screenshots.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use rayon::prelude::*;
use serde_json::json;

use crate::system::{InstalledApp, NamedPath, SystemInfo};

const IDENTITY: [&str; 6] = ["-c", "user.name=Demo", "-c", "user.email=demo@example.com", "-c", "commit.gpgsign=false"];
const DUMMY_KEY: &str = "-----BEGIN OPENSSH PRIVATE KEY-----\nnot-a-real-key\n-----END OPENSSH PRIVATE KEY-----\n";

fn put(file: PathBuf, content: impl AsRef<[u8]>) -> io::Result<()> {
    fs::create_dir_all(file.parent().unwrap_or(&file))?;
    fs::write(file, content)
}

fn git(repo: &Path, args: &[&str]) -> io::Result<()> {
    let output = Command::new("git").args(IDENTITY).arg("-C").arg(repo).args(args).output()?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(String::from_utf8_lossy(&output.stderr).into_owned()))
}

fn commit(repo: &Path, file: &str) -> io::Result<()> {
    put(repo.join(file), "demo\n")?;
    git(repo, &["add", "--all"])?;
    git(repo, &["commit", "--quiet", "--message", &format!("Add {file}")])
}

fn create_repo(repo: &Path) -> io::Result<()> {
    fs::create_dir_all(repo)?;
    git(repo, &["init", "--quiet", "--initial-branch=main"])?;
    put(repo.join(".gitignore"), ".env\nnode_modules\ndata/\n")?;
    commit(repo, "README.md")
}

fn push_to_fake_remote(repo: &Path, name: &str, remotes: &Path) -> io::Result<()> {
    let bare = remotes.join(format!("{name}.git"));
    fs::create_dir_all(&bare)?;
    git(&bare, &["init", "--quiet", "--bare"])?;
    git(repo, &["remote", "add", "origin", &bare.to_string_lossy()])?;
    git(repo, &["push", "--quiet", "origin", "main"])?;
    git(repo, &["remote", "set-url", "origin", &format!("https://example.com/demo/{name}.git")])
}

fn create_repos(projects: &Path, remotes: &Path) -> io::Result<()> {
    ["shop-api", "notes-app", "tiny-game", "landing-page"].par_iter().try_for_each(|name| {
        let repo = projects.join(name);
        create_repo(&repo)?;
        if *name == "tiny-game" { Ok(()) } else { push_to_fake_remote(&repo, name, remotes) }
    })?;
    let shop = projects.join("shop-api");
    commit(&shop, "src/checkout.ts")?;
    commit(&shop, "src/refunds.ts")?;
    put(shop.join(".env"), "STRIPE_KEY=demo\n")?;
    put(shop.join(r"data\orders.sqlite"), vec![0; 180_000])?;
    put(shop.join(r"node_modules\left-pad\index.js"), "demo\n")?;
    let notes = projects.join("notes-app");
    put(notes.join(r"src\draft.ts"), "demo\n")?;
    put(notes.join(".env.local"), "API_URL=demo\n")
}

pub fn create_sandbox(root: &Path) -> io::Result<SystemInfo> {
    let home = root.join("home");
    let roaming = home.join(r"AppData\Roaming");
    let local = home.join(r"AppData\Local");
    let one_drive = home.join("OneDrive");
    let vault = home.join("Second Brain");
    let chrome = local.join(r"Google\Chrome\User Data\Default");
    let edge = local.join(r"Microsoft\Edge\User Data\Default");

    create_repos(&home.join("projects"), &root.join("remotes"))?;
    put(home.join(r".ssh\id_ed25519"), DUMMY_KEY)?;
    put(home.join(r".ssh\id_ed25519.pub"), "demo\n")?;
    put(home.join(".gitconfig"), "demo\n")?;
    put(home.join(r".claude\projects\shop\chat.jsonl"), vec![0; 900_000])?;
    put(home.join(r".ollama\models\blobs\model"), vec![0; 4_000_000])?;
    put(home.join(r"Desktop\tax-2026.pdf"), vec![0; 320_000])?;
    put(home.join(r"Downloads\setup.exe"), vec![0; 2_400_000])?;
    put(home.join(r"Documents\passwords.kdbx"), vec![0; 4_000])?;
    put(home.join(r"Documents\My Games\Skyrim\save1.ess"), vec![0; 1_300_000])?;
    put(home.join(r"Saved Games\Hollow Knight\user1.dat"), vec![0; 80_000])?;
    put(one_drive.join(r"Pictures\trip.jpg"), vec![0; 2_000_000])?;
    put(vault.join("Ideas.md"), "demo\n")?;
    put(roaming.join(r"obsidian\obsidian.json"), json!({ "vaults": { "one": { "path": &vault } } }).to_string())?;
    put(roaming.join(r"Code\User\settings.json"), "{}\n")?;
    put(chrome.join("Preferences"), json!({ "account_info": [] }).to_string())?;
    put(chrome.join("Bookmarks"), "{}")?;
    put(edge.join("Preferences"), json!({ "account_info": [{}] }).to_string())?;
    put(edge.join("Bookmarks"), "{}")?;

    Ok(SystemInfo {
        folders: vec![
            NamedPath::new("Desktop", home.join("Desktop")),
            NamedPath::new("Documents", home.join("Documents")),
            NamedPath::new("Downloads", home.join("Downloads")),
            NamedPath::new("Pictures", one_drive.join("Pictures")),
        ],
        cloud_roots: vec![NamedPath::new("OneDrive", one_drive)],
        apps: [("Firefox", "150.0"), ("Steam", "")]
            .map(|(name, version)| InstalledApp { name: name.to_owned(), version: version.to_owned(), folder: None })
            .to_vec(),
        system_drive: root.to_string_lossy().chars().take(2).collect(),
        drives: Vec::new(),
        wsl_distros: Vec::new(),
        home,
        roaming,
        local,
    })
}
