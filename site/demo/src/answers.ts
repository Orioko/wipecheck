import type { Channel } from '@tauri-apps/api/core';
import { pause } from '../../../web/src/lib/pause.ts';
import { DEFAULT_SETTINGS, type Settings, type ThemeChoice } from '../../../web/src/settings/settings.ts';
import type { BackupProgress, InstallProgress, ReportItem, ScanProgress } from '../../../web/src/types.ts';
import { Copies } from './copies.ts';
import type { Disk } from './disk/Disk.ts';
import { DRIVES } from './madeUpDrives.ts';
import { narrowReport } from './narrowReport.ts';
import { NewPc } from './newPc.ts';
import type { Outside } from './outside/Outside.ts';
import { createOutsideAnswers } from './outside/outsideAnswers.ts';
import { Programs } from './programs.ts';
import { SavedCopy } from './savedCopy.ts';
import { scan } from './scan.ts';
import { stopWork } from './work.ts';

/** `after` begins on a new Windows with a copy from the old one. */
export type Act = 'before' | 'after';

export interface DemoOptions {
  act: Act;
  language: string | null;
  theme: ThemeChoice;
  onTheme: (theme: ThemeChoice) => void;
  disk: Disk;
  outside: Outside;
}

type Answer = (args: any) => unknown;

/** An answer that changes nothing has to be seen as well. */
const CHECK_MS = 700;

const tellBy =
  <Progress>(channel: Channel<Progress>) =>
  (progress: Progress) =>
    channel.onmessage(progress);

/** Stands in for the Rust side of the window. */
export function createAnswers({ act, language, theme, onTheme, disk, outside }: DemoOptions): Record<string, Answer> {
  const copies = new Copies(disk);
  const copy = new SavedCopy(act, disk);
  const programs = new Programs();
  const newPc = new NewPc(disk, copy, programs);
  let settings: Settings = { ...DEFAULT_SETTINGS, language, theme };

  const isThere = (item: ReportItem) => act === 'before' || newPc.has(item);

  return {
    load_settings: () => settings,
    save_settings: (args: { settings: Settings }) => {
      settings = args.settings;
      onTheme(settings.theme);
    },
    scan: async ({ onProgress }: { onProgress: Channel<ScanProgress> }) => {
      const report = await scan(copies.compare(), tellBy(onProgress));
      return report && narrowReport(report, isThere, settings.skippedFolders);
    },
    stop_scan: stopWork,
    list_drives: () => DRIVES,
    backup: (args: { ids: string[]; destination: string; onProgress: Channel<BackupProgress> }) =>
      copies.make(args.ids, args.destination, tellBy(args.onProgress)),
    check_last_copy: ({ onProgress }: { onProgress: Channel<BackupProgress> }) => copies.check(tellBy(onProgress)),
    unlock_last_copy: () => copies.compare(),
    stop_copying: stopWork,
    has_password: () => copies.hasPassword,
    set_password: ({ password }: { password: string | null }) => {
      copies.hasPassword = password !== null;
    },
    save_guide: ({ folder, title, page }: { folder: string; title: string; page: string }) =>
      copies.addGuide(folder, `${title}.html`, page),
    find_copies: () => (act === 'after' ? [copy.describe()] : []),
    open_copy: newPc.openCopy,
    unlock_copies: newPc.openCopy,
    check_copy_again: async () => {
      await pause(CHECK_MS);
      return newPc.openCopy();
    },
    restore: (args: { ids: string[]; replaces: boolean; onProgress: Channel<BackupProgress> }) =>
      newPc.putBack(args.ids, args.replaces, tellBy(args.onProgress)),
    install_programs: (args: { ids: string[]; onProgress: Channel<InstallProgress> }) =>
      programs.install(args.ids, tellBy(args.onProgress)),
    watch_closing: () => {},
    unwatch_closing: () => {},
    stop_and_close: () => {},
    trust_repos: () => {},
    close_app: () => {},
    ...createOutsideAnswers({ outside, disk, copies, copy, newPc }),
  };
}
