import type { Channel } from '@tauri-apps/api/core';
import { DEFAULT_SETTINGS, type Settings, type ThemeChoice } from '../../../web/src/settings/settings.ts';
import type { BackupProgress, InstallProgress, ScanProgress } from '../../../web/src/types.ts';
import { Copies } from './copies.ts';
import { DRIVES } from './madeUpDrives.ts';
import { NewPc } from './newPc.ts';
import { scan } from './scan.ts';
import { stopWork } from './work.ts';

/** `after` begins on a new Windows with a copy from the old one. */
export type Act = 'before' | 'after';

export interface DemoOptions {
  act: Act;
  language: string | null;
  theme: ThemeChoice;
  onTheme: (theme: ThemeChoice) => void;
  /** A button leads out of the program, where the demo has nothing to show. */
  onLeave: () => void;
}

type Answer = (args: any) => unknown;

const tellBy =
  <Progress>(channel: Channel<Progress>) =>
  (progress: Progress) =>
    channel.onmessage(progress);

/** Stands in for the Rust side of the window. */
export function createAnswers({ act, language, theme, onTheme, onLeave }: DemoOptions): Record<string, Answer> {
  const copies = new Copies();
  const newPc = new NewPc();
  let settings: Settings = { ...DEFAULT_SETTINGS, language, theme };

  /** There are no files and no other programs here. */
  const leave = () => {
    onLeave();
    return null;
  };

  return {
    load_settings: () => settings,
    save_settings: (args: { settings: Settings }) => {
      settings = args.settings;
      onTheme(settings.theme);
    },
    scan: ({ onProgress }: { onProgress: Channel<ScanProgress> }) => scan(copies.compare(), tellBy(onProgress)),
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
    save_guide: () => {},
    find_copies: () => (act === 'after' ? [newPc.findCopy()] : []),
    open_copy: newPc.openCopy,
    unlock_copies: newPc.openCopy,
    check_copy_again: newPc.openCopy,
    restore: (args: { ids: string[]; replaces: boolean; onProgress: Channel<BackupProgress> }) =>
      newPc.putBack(args.ids, args.replaces, tellBy(args.onProgress)),
    install_programs: (args: { ids: string[]; onProgress: Channel<InstallProgress> }) =>
      newPc.install(args.ids, tellBy(args.onProgress)),
    watch_closing: () => {},
    unwatch_closing: () => {},
    stop_and_close: () => {},
    trust_repos: () => {},
    close_app: () => {},
    pick_folder: leave,
    browse_copies: leave,
    pick_drive_folder: leave,
    pick_item_folder: leave,
    open_guide: leave,
    open_backup: leave,
    open_browser: leave,
    open_copy_folder: leave,
    open_docker: leave,
    open_page: leave,
    open_program_list: leave,
    open_replaced: leave,
    show_item: leave,
    show_link: leave,
    show_restored: leave,
    show_saved: leave,
    export_wsl: leave,
    find_recovery_key: leave,
  };
}
