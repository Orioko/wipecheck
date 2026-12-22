# Wipecheck

**Find out what you would lose if you wiped your Windows PC today.**

Backup tools copy the folders you point them at. The hard part is remembering what to point at: the branch you never pushed, the `.env` file Git ignores, the SSH key, the saves of a game you finished last winter. Wipecheck looks for these things on all your drives and copies what you pick to another one.

![Report of a demo profile](docs/report.png)

## What it finds

| | Counts as lost | Counts as safe |
|---|---|---|
| **Code** | Unpushed commits, uncommitted files, stashes, submodules, repositories without an online remote, files that Git ignores | Repositories that look fully pushed |
| **Secrets** | SSH and GPG keys, `.env` files, KeePass databases, certificates | |
| **Files** | Personal folders, other folders and loose files on your drives | Folders inside OneDrive, Dropbox or Google Drive |
| **Notes and games** | Obsidian vaults, saves in `Saved Games`, `My Games`, `LocalLow` and Unreal folders | |
| **Apps** | Browser profiles without an account, Firefox and Thunderbird, editors, OBS, Anki, hidden folders of command-line tools, WSL and Docker disks | Browsers signed in to an account, AI model caches, installed programs |

You can look at the result in two ways: reinstalling Windows on the system drive, or moving to a new PC.

A copy goes into a new folder with a `manifest.json`. It records where every item came from, whether it is complete, and which files could not be copied.

## Install

Download the installer from [Releases](https://github.com/Orioko/wipecheck/releases). It needs no administrator rights.

The installer is not signed, so Windows SmartScreen will warn you. You can compare its hash with `SHA256SUMS.txt`, or [build it yourself](#development).

Wipecheck is tested on Windows 11. [Git](https://git-scm.com) is needed to check repositories. Without it, all of them are reported as at risk.

## Privacy

- The scan only reads. It never fetches from Git remotes and never opens your documents.
- It does read browser preferences (to see whether an account is signed in), the Dropbox and Obsidian folder lists, Git data and changed files in repositories, and the first 64 bytes of files in `.ssh`.
- Wipecheck sends nothing to the internet. The window is drawn by Microsoft Edge WebView2, a part of Windows.
- **Copies are not encrypted.** They can hold keys and passwords, so keep the drive safe.

## What it does not do

- Put a copy back, or move it over the network.
- Export browser passwords, WSL distros or Docker volumes. The report says how to do it by hand.
- Check that a cloud has finished syncing, or that a Git remote still exists.
- Look at Microsoft Store apps, other Windows accounts, or apps in `AppData` that it does not know.
- Follow links to folders.
- List download caches of tools, such as `.cargo`, `.nuget`, `.vscode` and `.android`, in the home folder.

## Development

You need [Rust](https://rustup.rs), the Microsoft C++ Build Tools with the "Desktop development with C++" workload, and [Node.js](https://nodejs.org) 24 or newer.

```powershell
npm install
npm run demo
```

`npm run demo` opens the app with a made-up profile. `npm run dev` scans your real PC.

| Command | What it does |
|---|---|
| `npm run scan` | Prints the report in the terminal, add `-- --json` for JSON |
| `npm test` | Runs the Rust tests |
| `npm run lint` | Checks the Rust code |
| `npm run typecheck` | Checks the interface code |
| `npm run build` | Builds the installer in `target/release/bundle/nsis` |

The scanner lives in `crates/core`, and each check is one file in `crates/core/src/detectors`. To add a check, write a `detect` function and list it in `detectors/mod.rs`. The window is in `src-tauri`, the interface in `web`.

## License

[MIT](LICENSE)
