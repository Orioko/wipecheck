import type { MessageKey } from './i18n/locales.ts';

export type MessageValue = string | number | Message | Message[];

/** What to say without the language, see `Message` in the core. */
export interface Message {
  key: MessageKey;
  args?: Record<string, MessageValue>;
}

export type Fate = 'lost' | 'redownload' | 'cloud' | 'unknown';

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
  /** Local time without a zone, if it helps to decide. */
  changedAt: string | null;
  sensitive: boolean;
  canCopy: boolean;
}

export interface ScanProblem {
  path: string;
  message: Message;
}

/** A drive on the same disk as Windows. */
export interface Neighbour {
  drive: string;
  totalBytes: number | null;
}

export interface ComparedFolder {
  path: string;
  /** The folder around it. */
  destination: string;
  isEncrypted: boolean;
  /** There is a page in it that says how to put the files back. */
  hasGuide: boolean;
  /** The program itself lies next to it. */
  hasProgram: boolean;
}

/** An item that a copy has in another state. */
export interface ChangedItem {
  id: string;
  files: string[];
  fileCount: number;
}

/** What the copies of this Windows have of the report. */
export interface Comparison {
  /** Local time without a zone. */
  createdAt: string;
  folder: string;
  /** The copies that hold the saved items. */
  folders: ComparedFolder[];
  saved: string[];
  links: SkippedLink[];
  /** Those of the saved items whose files in the copy were found damaged or gone. */
  damaged: string[];
  changed: ChangedItem[];
  /** Without its password an encrypted copy can only show names, sizes and times. */
  isLocked: boolean;
}

/** What came out of reading every file of the copies again. */
export interface CopyCheck {
  fileCount: number;
  badFiles: string[];
  badCount: number;
  /** Items that no longer count as saved. */
  badItems: string[];
  /** Copies of older versions, which cannot tell a damaged file from a good one. */
  unknownCopies: number;
  cancelled: boolean;
}

export interface ScanReport {
  createdAt: string;
  durationMs: number;
  systemDrive: string;
  besideWindows: Neighbour[];
  /** Letters of drives that may be on the same disk as Windows. */
  unknownDisks: string[];
  windowsBytes: number | null;
  items: ReportItem[];
  problems: ScanProblem[];
  skipped: string[];
  /** Nothing without a copy of this Windows. */
  comparison: Comparison | null;
}

export interface ScanProgress {
  label: Message;
  done: number;
  total: number;
}

export interface BackupProgress extends ScanProgress {
  copiedBytes: number;
  /** The part of `copiedBytes` that was in place already, so it says nothing about the speed. */
  keptBytes: number;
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
  /** The files open only with a password. */
  isEncrypted: boolean;
  /** The program itself lies next to the copy. */
  hasProgram: boolean;
  cancelled: boolean;
}

/** What of a copy cannot be read without a password. */
export type PasswordNeed = 'nothing' | 'some' | 'all';

/** A copy to choose from. Times are local and have no zone. */
export interface FoundCopy {
  id: string;
  folder: string;
  /** Empty in copies of older versions. */
  pcName: string;
  createdAt: string;
  itemCount: number;
  /** Windows was installed again after this copy, or it is a copy of another PC. */
  isFromOtherWindows: boolean;
  password: PasswordNeed;
}

export interface RestoreItem {
  id: string;
  category: Category;
  title: Message;
  titleIsPrivate: boolean;
  sensitive: boolean;
  sizeBytes: number;
  oldPath: string;
  path: string;
  copiedAt: string;
  /** Goes into Windows itself and not into a folder. */
  isSetting: boolean;
  /** What has to be done before it can be put back. */
  obstacle: Message | null;
  /** The program that has to be closed first. */
  openApp: string | null;
  /** Everything of it is in the copies. */
  isComplete: boolean;
  /** Other programs cannot open its files in the copy. */
  isEncrypted: boolean;
  /** How many files come from an earlier copy, because the last one lacks them. */
  olderFiles: number;
}

/** A drive that this PC does not have, and the folder that takes its files. */
export interface MovedDrive {
  drive: string;
  folder: string;
}

export interface ProgramChoice {
  id: string;
  name: string;
  /** A part of Windows that programs bring along. */
  isComponent: boolean;
  isInstalled: boolean;
}

export interface ProgramsReport {
  programs: ProgramChoice[];
  /** Names of programs that winget does not know. */
  byHand: string[];
  hasWinget: boolean;
}

export type InstallOutcome =
  | { state: 'installed' | 'alreadyThere' | 'needsRestart' }
  | { state: 'failed'; message: Message };

export interface InstallProgress {
  id: string;
  /** Nothing while the program is being installed. */
  outcome: InstallOutcome | null;
}

export interface RestoreReport {
  copy: FoundCopy;
  items: RestoreItem[];
  drives: MovedDrive[];
  /** Named in the copy, but their files are not there. */
  absent: Message[];
  /** Folders with files that were replaced before the copy was opened again. */
  replaced: string[];
  hasProgramList: boolean;
  /** Nothing if the copy has only the names of the programs. */
  programs: ProgramsReport | null;
  /** The copy can tell of every file whether it is still intact. */
  hasChecksums: boolean;
  /** Copies that need another password. What is in them is not in this report. */
  lockedCopies: number;
}

/** Files that are on this PC and are not the same as in the copy. */
export interface DifferentFiles {
  id: string;
  files: string[];
  fileCount: number;
}

export interface FailedItem extends FailedCopy {
  id: string;
  /** The copy itself has lost these files, so another attempt cannot help. */
  isFinal: boolean;
}

export interface RestoreSummary {
  returned: string[];
  different: DifferentFiles[];
  failed: FailedItem[];
  /** Folders with the files that were replaced. */
  replaced: string[];
  cancelled: boolean;
}

export type DriveKind = 'fixed' | 'removable' | 'network';

export interface DriveChoice {
  root: string;
  label: string;
  kind: DriveKind;
  isSystem: boolean;
  isPortable: boolean;
  /** On the same disk as Windows. Nothing if it is not known. */
  isBesideWindows: boolean | null;
  freeBytes: number;
  totalBytes: number;
}
