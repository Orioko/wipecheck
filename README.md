# Wipecheck

**Find out what you would lose if you wiped your Windows PC today.**

Backup tools copy the folders you point them at. The hard part is remembering what to point at: the branch you never pushed, the `.env` file Git ignores, the SSH key, the saves of a game you finished last winter. Wipecheck looks for these things on all your drives and copies what you pick to another one.

![Report of a demo profile](docs/report.png)

## What it finds

| | Counts as lost | Counts as safe |
|---|---|---|
| **Code** | Unpushed commits, uncommitted files, stashes, submodules, commits under your own tags, repositories without an online remote, files that Git ignores | Repositories that look fully pushed |
| **Keys and passwords** | SSH and GPG keys, `.env` files, KeePass databases, certificates, recovery keys of drives encrypted with BitLocker | |
| **Files** | Personal and public folders, other folders and loose files on your drives | Folders inside OneDrive, Dropbox or Google Drive |
| **Notes and games** | Obsidian vaults, saves in `Saved Games`, `My Games`, `LocalLow` and Unreal folders | |
| **Apps** | Browser profiles without sync, Firefox and Thunderbird, editors, OBS, Anki, hidden folders of command-line tools, WSL and Docker disks | Browsers that sync with an account, AI model caches, installed programs |

Programs keep their data in `AppData`, and no list has all of them. Folders there that Wipecheck does not know are shown as **Check these yourself**, with their size and the date of the last change. They are not ticked, so look through them and tick what you want to keep.

You can look at the result in two ways: reinstalling Windows on the system drive, or moving to a new PC.

A scan can be cancelled at any time. The report leads you through three parts:

1. **Get ready.** Close programs that keep their files locked, and say which repositories of an older Windows are yours.
2. **Save a copy.** Everything that would be lost is already ticked. Wipecheck suggests a drive and never copies to the one with Windows. If a drive shares its physical disk with Windows, it is not suggested, and the report warns you: delete all partitions in Windows Setup, and that drive is gone as well. If Windows does not say which disk a drive is on, the report tells you to check it.
3. **Do the rest by hand.** Some things cannot be solved by copying files, such as browser passwords or a cloud that is still syncing. Each of them is a step with a short explanation and a button that opens the right place.

Every file is read back from the other drive and compared with the original. A file that differs is copied again, and if that does not help, it is reported as not saved.

A copy goes into a new folder with a `manifest.json`. It records where every item came from, whether it is complete, which files could not be copied, and which links to other folders were left out. The file `checksums.sha256` has the SHA-256 of every file. Wipecheck needs it to notice damage and says so if the list itself is gone or incomplete. You can check a copy without Wipecheck too: `sha256sum --check checksums.sha256`.

Next to it is a page called "How to put the files back". It opens in any browser and says for every item where it was, in case you want to put the files back by hand. The PC does not go to sleep while a scan or a copy runs.

## After the reinstall

Install Wipecheck on the new Windows, connect the drive with the copy and press **Put the files back**. Wipecheck finds the copy by itself, or you choose its folder.

- Every item goes to the folder where it was, even if your user name is different now or Windows keeps Documents and the desktop in another place.
- If the PC no longer has one of the old drives, you choose a folder for its files.
- A file on this PC that is not the same as the saved one stays as it is until you decide. If you take the one from the copy, the other file moves to a folder of its own.
- An item counts as back only when all its files are there. If a file is missing in the copy or got damaged there, Wipecheck names it. A file that was locked during the last copy comes from an earlier one, if it is there.
- A browser has to make its profile first: install it, open it once and close it. Then Wipecheck puts the saved one back.
- Programs are not installed. The copy has a list of what you had.

## Settings

The gear in the top right corner opens the settings:

- **Language:** English, 简体中文, Español, Português (Brasil), Deutsch, Français, 日本語 and Русский. At first Wipecheck follows the language of Windows.
- **Theme:** light, dark or the same as Windows.
- **Scan:** drives and folders to skip. The report lists them, so you know what it does not cover.
- **Names:** hide names and paths in every new report.
- **Copies:** the folder to copy to by default.

Wipecheck keeps them in `%APPDATA%\dev.wipecheck.desktop\settings.json`.

## Install

Download the installer from [Releases](https://github.com/Orioko/wipecheck/releases). It needs no administrator rights.

The installer is not signed, so Windows SmartScreen will warn you. You can compare its hash with `SHA256SUMS.txt`, or [build it yourself](#development).

Wipecheck is tested on Windows 11. [Git](https://git-scm.com) is needed to check repositories. Without it, all of them are reported as at risk.

## Privacy

- The scan only reads. It never fetches from Git remotes and never opens your documents.
- The settings of a repository can tell Git to start programs. Wipecheck switches that off, so scanning a folder from a stranger starts nothing. If it cannot, it does not compare the files and counts the repository as at risk.
- When it starts, Wipecheck looks for its own copies on the connected drives. It writes nothing to this PC until you press the button that puts the files back.
- It does read browser preferences (to see whether an account syncs), the number of saved passwords but not the passwords, the Dropbox and Obsidian folder lists, Git data and changed files in repositories, and the first 64 bytes of files in `.ssh`.
- Wipecheck sends nothing to the internet. Two buttons open a website in your browser: the one of Git if Git is missing, and your Microsoft account if a BitLocker key may be kept there. The window is drawn by Microsoft Edge WebView2, a part of Windows.
- Saying that a repository is yours counts until you close Wipecheck. The settings of Git stay as they are.
- **Copies are not encrypted.** They can hold keys and passwords, so keep the drive safe.

## What it does not do

- Move a copy over the network. You carry it to the new Windows on a drive.
- Export browser passwords or Docker volumes. The report opens the right program and says what to do there. WSL distros can be saved with a button.
- Check that a cloud has finished syncing, or that a Git remote still exists.
- Say what is in the folders of programs that it does not know, or look into `ProgramData`, where services such as databases keep their files.
- Look into other Windows accounts and locked drives. The report names them, so you can check them yourself.
- Follow links to folders. The report names folders with such links, and after a copy it lists those that were left out.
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
| `npm test` | Runs all tests |
| `npm run lint` | Checks the Rust code |
| `npm run typecheck` | Checks the interface code |
| `npm run build` | Builds the installer in `target/release/bundle/nsis` |

The scanner lives in `crates/core`, and each check is one file in `crates/core/src/detectors`. To add a check, write a `detect` function and list it in `detectors/mod.rs`. The window is in `src-tauri`, the interface in `web`.

### Texts and languages

Every text lives in `locales`, one file per language, and a new feature needs its texts in all of them. `interface` holds the texts of the window, `messages` holds what the scanner says, with the same names as in `crates/core/src/message/mod.rs`. The tests fail when a language lacks a text, a placeholder or a plural form.

To add a language, copy `locales/en.json`, translate it and list it in `web/src/i18n/locales.ts`. Corrections from native speakers are welcome.

## License

[MIT](LICENSE)
