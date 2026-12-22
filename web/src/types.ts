import type { MessageKey } from './i18n/locales.ts';

export type MessageValue = string | number | Message | Message[];

/** What to say without the language, see `Message` in the core. */
export interface Message {
  key: MessageKey;
  args?: Record<string, MessageValue>;
}

export type Fate = 'lost' | 'redownload' | 'cloud';

export type Category =
  | 'secrets'
  | 'code'
  | 'notes'
  | 'files'
  | 'games'
  | 'browsers'
  | 'settings'
  | 'virtual'
  | 'models'
  | 'apps';

export interface ReportItem {
  id: string;
  category: Category;
  title: Message;
  titleIsPrivate: boolean;
  path: string;
  fate: Fate;
  reason: Message;
  detail: Message | null;
  manualStep: Message | null;
  sizeBytes: number | null;
  sensitive: boolean;
  canCopy: boolean;
}

export interface ScanProblem {
  path: string;
  message: Message;
}

export interface ScanReport {
  createdAt: string;
  durationMs: number;
  systemDrive: string;
  items: ReportItem[];
  problems: ScanProblem[];
  skipped: string[];
}

export interface ScanProgress {
  label: Message;
  done: number;
  total: number;
}

export interface BackupProgress extends ScanProgress {
  copiedBytes: number;
  totalBytes: number;
}

export interface FailedCopy {
  title: Message;
  message: Message;
  files: string[];
  fileCount: number;
}

/** A link to a folder whose content is not in the copy. */
export interface SkippedLink {
  path: string;
  target: string;
}

export interface BackupSummary {
  folder: string;
  saved: string[];
  failed: FailedCopy[];
  /** Where the files of every item are inside the folder. */
  places: Record<string, string>;
  links: SkippedLink[];
  cancelled: boolean;
}

export type DriveKind = 'fixed' | 'removable' | 'network';

export interface DriveChoice {
  root: string;
  label: string;
  kind: DriveKind;
  isSystem: boolean;
  isPortable: boolean;
  freeBytes: number;
  totalBytes: number;
}
