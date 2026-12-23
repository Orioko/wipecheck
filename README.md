# Wipecheck

**Find out what you would lose if you wiped your Windows PC today.**

**[Download the installer](https://github.com/Orioko/wipecheck/releases/download/v0.7.0/Wipecheck_0.7.0_x64-setup.exe)**, which suits most people, or the [portable version](https://github.com/Orioko/wipecheck/releases/download/v0.7.0/Wipecheck_0.7.0_x64-portable.exe), which runs from a USB stick. Both are for 64-bit Windows 10 and 11. [Will it run on my PC?](#will-it-run-on-my-pc)

Backup tools copy the folders you point them at. The hard part is remembering what to point at: the branch you never pushed, the `.env` file Git ignores, the SSH key, the saves of a game you finished last winter. Wipecheck looks for these things on all your drives and copies what you pick to another one.

You can also [try it in the browser](https://orioko.github.io/wipecheck/) with a made-up PC first.

![Wipecheck scans a made-up PC, lists what would be lost, leaves out a folder that nobody needs and copies the rest to another drive](docs/tour.gif)

The PC in the recording is made up, and the copying is sped up.

## What it finds

| | Counts as lost | Counts as safe |
|---|---|---|
| **Code** | Unpushed commits, uncommitted files, stashes, submodules, commits under your own tags, repositories without an online remote, files that Git ignores | Repositories that look fully pushed |
| **Keys and passwords** | SSH and GPG keys, `.env` files, KeePass databases, certificates, recovery keys of drives encrypted with BitLocker | |
| **Files** | Personal and public folders, other folders and loose files on your drives, files that OneDrive has not uploaded yet | Folders inside OneDrive, Dropbox or Google Drive |
| **Notes and games** | Obsidian vaults, saves in `Saved Games`, `My Games`, `LocalLow` and Unreal folders, saves, screenshots and recordings in Steam, saves next to the game itself | |
| **Windows itself** | Wi-Fi networks with their passwords, environment variables, tasks that you added to Task Scheduler, your own lines in `hosts`, network drives, Remote Desktop addresses | |
| **Apps** | Browser profiles without sync, Firefox and Thunderbird, editors, OBS, Anki, hidden folders of command-line tools, WSL and Docker disks, settings that PuTTY, WinSCP, HeidiSQL, WinRAR and a few others keep in the registry | Browsers that sync with an account, AI model caches, installed programs |

Programs keep their data in `AppData`, and no list has all of them. Folders there that Wipecheck does not know are shown as **Check these yourself**, with their size and the date of the last change. Up to 10 MB each they go into the copy right away. The larger ones are not ticked, so look through them and tick what you want to keep.

Whatever you do not need, leave out with the button in its row. No file is deleted. The item moves to **Left out by you** at the end of the report and stays there in the next scans until something new is in it. The data of an unknown program changes all the time, so it comes back only when it has more than doubled. You can put everything back at any time.

You can look at the result in two ways: reinstalling Windows on the system drive, or moving to a new PC.

Press `Ctrl+F` in the report to find a folder or a program. The answer says whether it would be lost, and you can tick it right there. If something is in a place that the report only names, such as a synced folder, the search says that too.

A scan can be cancelled at any time. The report leads you through three parts:

1. **Get ready.** Close programs that keep their files locked, and say which repositories of an older Windows are yours.
2. **Save a copy.** Everything that would be lost is already ticked. Wipecheck suggests a drive and never copies to the one with Windows. If a drive shares its physical disk with Windows, it is not suggested, and the report warns you: delete all partitions in Windows Setup, and that drive is gone as well. If Windows does not say which disk a drive is on, the report tells you to check it.
3. **Do the rest by hand.** Some things cannot be solved by copying files, such as browser passwords or a cloud that is still syncing. Each of them is a step with a short explanation and a button that opens the right place.

A copy can have a password. Set it before you copy, and the files in the copy open only with it. Read [what a password does](#a-copy-with-a-password) first: nobody can recover a forgotten one.

While a copy runs, Wipecheck says how long it will still take. Every file is read back from the other drive and compared with the original. A file that differs is copied again, and if that does not help, it is reported as not saved.

A copy goes into a new folder with a `manifest.json`. It records where every item came from, whether it is complete, which files could not be copied, and which links to other folders were left out. The file `checksums.sha256` has the SHA-256 of every file. Wipecheck needs it to notice damage and says so if the list itself is gone or incomplete. You can check a copy without Wipecheck too: `sha256sum --check checksums.sha256`.

Next to it is a page called "How to put the files back". It opens in any browser and says for every item where it was, in case you want to put the files back by hand. The PC does not go to sleep while a scan or a copy runs.

## Is the last copy still good?

Scan again whenever you like. If a copy of this Windows is on a connected drive, Wipecheck compares every item with it and says what is new, what has changed and what is still the same. Only the difference is ticked, so you can see at a glance whether it is safe to wipe the PC today.

- A file counts as unchanged if its size and time are the same and nothing has written to it since the copy. Otherwise Wipecheck reads both files, up to 2 GB in one scan. Beyond that, the same size and time are enough, except for files that look like encrypted containers.
- An item that has changed is copied again as a whole. The older copy stays where it is.
- **Check the files of the copy** reads all of them again and compares them with `checksums.sha256`. Items with damaged or missing files no longer count as saved. Wipecheck remembers that until you close it, so copy them again right away.
- Without its password, an encrypted copy can only be compared by size and time. What Wipecheck cannot be sure about counts as changed until you enter the password.

## After the reinstall

Connect the drive with the copy, open `Wipecheck.exe` next to it and press **Put the files back**. Wipecheck puts itself there after every copy, so there is nothing to install. It finds the copy by itself, or you choose its folder.

- Every item goes to the folder where it was, even if your user name is different now or Windows keeps Documents and the desktop in another place.
- If the PC no longer has one of the old drives, you choose a folder for its files.
- A file on this PC that is not the same as the saved one stays as it is until you decide. If you take the one from the copy, the other file moves to a folder of its own.
- An item counts as back only when all its files are there. If a file is missing in the copy or got damaged there, Wipecheck names it. A file that was locked during the last copy comes from an earlier one, if it is there.
- A browser has to make its profile first: install it, open it once and close it. Then Wipecheck puts the saved one back.
- Programs come back with one button if the [winget](https://learn.microsoft.com/windows/package-manager/winget/) catalogue of Microsoft has them. Untick what you no longer need. For the others there is a list of names, because you have to get them yourself.
- Wi-Fi networks, environment variables and settings from the registry go back into Windows. Your `Path` only gets the folders that it lacks. If this PC has another setting already, you decide, and the one you replace is saved to a folder first.
- Tasks and lines in `hosts` do not go back by themselves: a task starts programs, and `hosts` belongs to the administrator. You get the files and a note on what to do with them.
- If the copy has a password, Wipecheck asks for it. A copy that you made with another password stays locked, and the report says so until you enter that one too.

## A copy with a password

- Every file is encrypted. The names of files, folders and programs stay readable, and so does the page that says how to put the files back.
- **A forgotten password means a lost copy.** Keep it somewhere else than on this PC: a password manager that is only here goes away together with Windows.
- The password counts for the copies you make from then on, until you close Wipecheck. Older copies stay as they are.
- The files are in the open format [age](https://age-encryption.org), so you do not depend on Wipecheck. The program `age` opens them with the key from the copy, which is locked with your password: `age -d -i wipecheck-key.age -o "$HOME\notes.txt" notes.txt.age`. It has to be version 1.3 or newer, and 1.4.0 is the one that was tested. The command opens one file at a time.
- The list of files is called `manifest-encrypted.json` there. Version 0.4 does not know about passwords, so it does not see such a copy.
- The name of a file can have 251 characters at most, because `.age` is added to it. Longer ones are reported as not saved. Marks such as "downloaded from the internet" are not kept.
- Wipecheck asks for at least 8 characters. Someone who has the drive can try passwords as long as they like, so a sentence is better than a word.

## Settings

The gear in the top right corner opens the settings:

- **Language:** English, 简体中文, Español, Português (Brasil), Deutsch, Français, 日本語 and Русский. At first Wipecheck follows the language of Windows.
- **Theme:** light, dark or the same as Windows.
- **Scan:** drives and folders to skip. The report lists them, so you know what it does not cover.
- **Names:** hide names and paths in every new report.
- **Copies:** the folder to copy to by default. Wipecheck also looks there for the last copy.

Wipecheck keeps them in `%APPDATA%\dev.wipecheck.desktop\settings.json`.

## Install

| File | For whom |
| --- | --- |
| [Installer](https://github.com/Orioko/wipecheck/releases/download/v0.7.0/Wipecheck_0.7.0_x64-setup.exe) | Most people. It adds Wipecheck to the Start menu. |
| [Portable version](https://github.com/Orioko/wipecheck/releases/download/v0.7.0/Wipecheck_0.7.0_x64-portable.exe) | If you do not want to install anything. It is one file that runs from any folder or USB stick. |

Both hold the same program, and neither needs administrator rights. Older versions are in [Releases](https://github.com/Orioko/wipecheck/releases).

### Will it run on my PC?

Settings → System → About shows which Windows you have, in the line "System type".

| Windows | Does it run? |
| --- | --- |
| Windows 11, 64-bit | Yes, tested |
| Windows 10, 64-bit | It should, but nobody has tried it yet. The portable version may need the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) of Microsoft, which the installer gets by itself. |
| Windows 11 on ARM | It should, but nobody has tried it yet |
| Windows 10 on ARM | No |
| 32-bit Windows | No |

[Git](https://git-scm.com) is needed to check repositories. Without it, all of them are reported as at risk.

### Windows shows a warning

The files are not signed yet, so Windows does not know who made them. Choose **More info**, then **Run anyway**. If the browser holds the file back, choose to keep it first.

If there is no **Run anyway**, this Windows is set to block unsigned programs, for example with Smart App Control, and Wipecheck cannot start on it.

### Check a file

This is optional. It shows whether somebody has changed the file. Run this in PowerShell and compare the result with `SHA256SUMS.txt` from the [release](https://github.com/Orioko/wipecheck/releases/latest). Capital letters make no difference.

```powershell
Get-FileHash "$HOME\Downloads\Wipecheck_0.7.0_x64-setup.exe"
```

You can also [build the program yourself](#development).

## Privacy

- The scan only reads. It never fetches from Git remotes and never opens your documents.
- The settings of a repository can tell Git to start programs. Wipecheck switches that off, so scanning a folder from a stranger starts nothing. If it cannot, it does not compare the files and counts the repository as at risk.
- When it starts, Wipecheck looks for its own copies on the connected drives. It writes nothing to this PC until you press the button that puts the files back.
- It does read browser preferences (to see whether an account syncs), the number of saved passwords but not the passwords, the Dropbox and Obsidian folder lists, Git data and changed files in repositories, and the first 64 bytes of files in `.ssh`. To compare the PC with the last copy, it reads files that may have changed since.
- From Windows it reads the names of your Wi-Fi networks, your scheduled tasks, `hosts` and the registry keys of the programs above. Passwords of Wi-Fi networks are read only to save them or to compare them with a copy.
- Wipecheck itself sends nothing to the internet. When you copy the list of your programs, it asks winget, a part of Windows, which of them are in the catalogue, and winget may load that catalogue from Microsoft. The button that installs programs lets winget download them from their publishers. Two more buttons open a website in your browser: the one of Git if Git is missing, and your Microsoft account if a BitLocker key may be kept there. The window is drawn by Microsoft Edge WebView2, a part of Windows.
- Saying that a repository is yours counts until you close Wipecheck. The settings of Git stay as they are.
- **Copies are not encrypted unless you set a password.** They can hold keys and passwords, also those of your Wi-Fi, so keep the drive safe.

## What it does not do

- Move a copy over the network. You carry it to the new Windows on a drive.
- Save settings that count for all users of the PC, such as system variables, tasks that only an administrator can see, or what other programs keep in the registry. Variables that start a program at every sign-in are left out on purpose.
- Export browser passwords or Docker volumes. The report opens the right program and says what to do there. WSL distros can be saved with a button.
- Check the uploads of Dropbox and Google Drive. Only OneDrive marks its files in a way that Windows can tell. For the others the report asks you to look yourself.
- Check that a Git remote still exists.
- Find saves that a game keeps in its own folder under an unusual name, or your mods there. It looks for folders such as `saves` and `SaveGames`.
- Say whether Steam already keeps a save in its cloud. Such a game is listed as well.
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
| `npm run site:dev` | Shows the page about the program |
| `npm run site:build` | Builds that page in `dist-site` |

The scanner lives in `crates/core`, and each check is one file in `crates/core/src/detectors`. To add a check, write a `detect` function and list it in `detectors/mod.rs`. The window is in `src-tauri`, the interface in `web`. The page about the program is in `site`. Its demo is the same interface with answers from `site/demo/src` instead of the scanner, so a new command needs an answer there as well.

### Texts and languages

Every text lives in `locales`, one file per language, and a new feature needs its texts in all of them. `interface` holds the texts of the window, `messages` holds what the scanner says, with the same names as in `crates/core/src/message/mod.rs`. The page has texts of its own in `site/locales`. The tests fail when a language lacks a text, a placeholder or a plural form.

To add a language, copy `locales/en.json` and `site/locales/en.json`, translate them and list the language in `web/src/i18n/locales.ts` and `site/src/i18n/texts.ts`. Corrections from native speakers are welcome.

## License

[MIT](LICENSE)
