import { Channel, invoke } from '@tauri-apps/api/core';
import type { Settings } from '../settings/settings.ts';
import type {
  BackupProgress,
  BackupSummary,
  Comparison,
  CopyCheck,
  DriveChoice,
  FoundCopy,
  InstallProgress,
  Message,
  RestoreReport,
  RestoreSummary,
  ScanProgress,
  ScanReport,
} from '../types.ts';

async function invokeWithProgress<Result, Progress>(
  command: string,
  args: Record<string, unknown>,
  onProgress: (progress: Progress) => void,
): Promise<Result> {
  let isRunning = true;
  const channel = new Channel<Progress>();
  channel.onmessage = (progress) => {
    if (isRunning) onProgress(progress);
  };
  try {
    return await invoke<Result>(command, { ...args, onProgress: channel });
  } finally {
    isRunning = false;
  }
}

/** Resolves to `null` if the scan was stopped. */
export const runScan = (onProgress: (progress: ScanProgress) => void) =>
  invokeWithProgress<ScanReport | null, ScanProgress>('scan', {}, onProgress);

export const runBackup = (ids: string[], destination: string, onProgress: (progress: BackupProgress) => void) =>
  invokeWithProgress<BackupSummary, BackupProgress>('backup', { ids, destination }, onProgress);

/** Reads every file of the last copy again. */
export const checkLastCopy = (onProgress: (progress: BackupProgress) => void) =>
  invokeWithProgress<CopyCheck, BackupProgress>('check_last_copy', {}, onProgress);

/** The same letter can be typed in two ways, and a password must not depend on that. */
const toPassword = (text: string) => text.normalize('NFC');

/** The next copies open only with this password. With `null` they are not encrypted. */
export const setPassword = (password: string | null) =>
  invoke<void>('set_password', { password: password && toPassword(password) });
export const hasPassword = () => invoke<boolean>('has_password');

/** Compares again, now also with the content of encrypted copies. */
export const unlockLastCopy = (password: string) =>
  invoke<Comparison>('unlock_last_copy', { password: toPassword(password) });

export const stopScan = () => invoke<void>('stop_scan');
/** Stops a backup, a restore or a check of a copy. */
export const stopCopying = () => invoke<void>('stop_copying');
export const pickFolder = () => invoke<string | null>('pick_folder');
/** Puts a page into a copy. `title` becomes the name of the file. */
export const saveGuide = (folder: string, title: string, page: string) =>
  invoke<void>('save_guide', { folder, title, page });
export const openGuide = (folder: string) => invoke<void>('open_guide', { folder });
export const openBackup = (folder: string) => invoke<void>('open_backup', { folder });
export const showItem = (id: string) => invoke<void>('show_item', { id });
/** Shows the folder behind a link that a copy has left out. */
export const showLink = (link: string) => invoke<void>('show_link', { link });
/** Resolves to the address of the settings page if it is on the clipboard now. */
export const openBrowser = (id: string) => invoke<string | null>('open_browser', { id });
export const closeApp = (id: string) => invoke<void>('close_app', { id });
export const trustRepos = (ids: string[]) => invoke<void>('trust_repos', { ids });
/** Resolves to the path of the archive. */
export const exportWsl = (id: string, destination: string) => invoke<string>('export_wsl', { id, destination });
export const openDocker = () => invoke<void>('open_docker');
export const findRecoveryKey = () => invoke<void>('find_recovery_key');
export const openPage = (page: 'installedPrograms' | 'gitDownload' | 'appInstaller') =>
  invoke<void>('open_page', { page });
/** Calls back when the user wants to close the window while something is being saved. */
export function watchClosing(onAttempt: () => void): () => void {
  const channel = new Channel<null>();
  channel.onmessage = onAttempt;
  void invoke('watch_closing', { onAttempt: channel });
  return () => void invoke('unwatch_closing');
}
export const stopAndClose = () => invoke<void>('stop_and_close');
export const findCopies = () => invoke<FoundCopy[]>('find_copies');
/** Resolves to `null` if the dialog was closed. */
export const browseCopies = () => invoke<FoundCopy[] | null>('browse_copies');
/** Without a password the encrypted copies stay locked. */
export const openCopy = (id: string, password?: string) =>
  invoke<RestoreReport>('open_copy', { id, password: password === undefined ? null : toPassword(password) });
/** Opens more copies of the same PC with another password. */
export const unlockCopies = (password: string) =>
  invoke<RestoreReport>('unlock_copies', { password: toPassword(password) });
export const checkCopyAgain = () => invoke<RestoreReport>('check_copy_again');
/** Resolves to `null` if the dialog was closed. */
export const pickDriveFolder = (drive: string) => invoke<RestoreReport | null>('pick_drive_folder', { drive });
/** Resolves to `null` if the dialog was closed. */
export const pickItemFolder = (id: string) => invoke<RestoreReport | null>('pick_item_folder', { id });
export const runRestore = (ids: string[], replaces: boolean, onProgress: (progress: BackupProgress) => void) =>
  invokeWithProgress<RestoreSummary, BackupProgress>('restore', { ids, replaces }, onProgress);
/** Installs programs of the old Windows, one after another. */
export const runInstall = (ids: string[], onProgress: (progress: InstallProgress) => void) =>
  invokeWithProgress<void, InstallProgress>('install_programs', { ids }, onProgress);
export const showRestored = (id: string) => invoke<void>('show_restored', { id });
export const showSaved = (id: string) => invoke<void>('show_saved', { id });
export const openCopyFolder = () => invoke<void>('open_copy_folder');
export const openReplaced = (folder: string) => invoke<void>('open_replaced', { folder });
export const openProgramList = () => invoke<void>('open_program_list');
export const listDrives = () => invoke<DriveChoice[]>('list_drives');
export const loadSettings = () => invoke<Settings>('load_settings');
export const saveSettings = (settings: Settings) => invoke<void>('save_settings', { settings });

/** Commands fail with a message, but Tauri itself fails with a plain text. */
export function toMessage(error: unknown): Message {
  const isMessage = typeof error === 'object' && error !== null && 'key' in error;
  return isMessage ? (error as Message) : { key: 'plain', args: { text: String(error) } };
}
