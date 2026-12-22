# Wipecheck

**See what you would lose if you wiped your Windows PC today, and save it first.**

Wipecheck scans your drives and sorts what it finds into groups:

- **You would lose:** unpushed commits, uncommitted files, stashes, `.env` files, SSH keys, KeePass databases, game saves, Obsidian vaults, app settings, WSL distros, folders that no cloud covers.
- **In the cloud, worth checking:** files inside OneDrive, Dropbox or Google Drive, and browsers signed in to an account.
- **Can be downloaded again:** repositories that are fully pushed, AI model caches, installed programs.
- **Stays on your other drives:** shown when you only reinstall Windows on the system drive.

Then it copies what you pick to another drive, with a `manifest.json` that records where everything came from.

## Install

Run the installer and open Wipecheck from the Start menu. It works on Windows 10 and 11 and needs no administrator rights. [Git](https://git-scm.com) has to be installed for the repository checks. Without it, every repository is reported as at risk.

## Privacy

- The scan only reads. It never fetches from Git remotes and never opens your documents.
- It reads the contents of a few config files: browser preferences (only to see whether an account is signed in), the Dropbox and Obsidian folder lists, `.git` data and changed files in repositories, and the first 64 bytes of files in `.ssh` to recognise private keys.
- Wipecheck itself sends nothing to the internet. The window is drawn by Microsoft Edge WebView2, a part of Windows.
- **Copies are not encrypted.** They can hold keys and passwords, so keep the drive safe.

## What it does not do yet

- Restore a copy automatically or move it to a new PC over the network.
- Export browser passwords, WSL distros or Docker volumes. The report tells you what to do by hand.
- Check that cloud sync has finished. It only knows that a file is inside a synced folder.
- Look at Microsoft Store apps, other Windows accounts, files lying directly in a drive root or home folder, or apps in `AppData` that are not on its list.

## Development

You need [Rust](https://rustup.rs), the Microsoft C++ Build Tools with the "Desktop development with C++" workload, and [Node.js](https://nodejs.org) for the interface.

```powershell
npm install
npm run dev
```

| Command | What it does |
|---|---|
| `npm run demo` | Opens the app with a made-up profile |
| `npm run scan` | Prints the report in the terminal, add `-- --json` for JSON |
| `npm test` | Runs the Rust tests |
| `npm run lint` | Checks the Rust code |
| `npm run typecheck` | Checks the interface code |
| `npm run build` | Builds the installer in `target/release/bundle/nsis` |

- `crates/core` finds and copies things. Each check is one file in `src/detectors`. To add one, write a `detect` function and list it in `src/detectors/mod.rs`.
- `crates/cli` prints the report in the terminal.
- `src-tauri` is the desktop window.
- `web` is the React interface.

## License

MIT
