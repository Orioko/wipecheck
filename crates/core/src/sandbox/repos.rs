use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use rayon::prelude::*;

use super::put;

const DEMO_CONFIG: [&str; 8] = [
    "-c",
    "user.name=Demo",
    "-c",
    "user.email=demo@example.com",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "protocol.file.allow=always",
];

pub fn git(repo: &Path, args: &[&str]) -> io::Result<()> {
    let output = Command::new("git").args(DEMO_CONFIG).arg("-C").arg(repo).args(args).output()?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(String::from_utf8_lossy(&output.stderr).into_owned()))
}

pub fn commit(repo: &Path, file: &str) -> io::Result<()> {
    put(repo.join(file), "demo\n")?;
    git(repo, &["add", "--all"])?;
    git(repo, &["commit", "--quiet", "--message", &format!("Add {file}")])
}

pub fn create_repo(repo: &Path) -> io::Result<()> {
    fs::create_dir_all(repo)?;
    git(repo, &["init", "--quiet", "--initial-branch=main"])?;
    put(repo.join(".gitignore"), ".env*\nnode_modules\ndata/\ndist/\n")?;
    commit(repo, "README.md")
}

/// Pushes to a folder, then points `origin` to a web address, so the repository looks saved online.
pub fn push_to_fake_remote(repo: &Path, bare: &Path) -> io::Result<()> {
    fs::create_dir_all(bare)?;
    git(bare, &["init", "--quiet", "--bare", "--initial-branch=main"])?;
    git(repo, &["remote", "add", "origin", &bare.to_string_lossy()])?;
    git(repo, &["push", "--quiet", "origin", "main"])?;
    git(repo, &["remote", "set-url", "origin", "https://example.com/demo.git"])
}

pub fn create_repos(projects: &Path, remotes: &Path) -> io::Result<()> {
    ["shop-api", "notes-app", "tiny-game", "landing-page"].par_iter().try_for_each(|name| {
        let repo = projects.join(name);
        create_repo(&repo)?;
        if *name == "tiny-game" { Ok(()) } else { push_to_fake_remote(&repo, &remotes.join(name)) }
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
