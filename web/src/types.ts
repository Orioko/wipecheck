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
  title: string;
  titleIsPrivate: boolean;
  path: string;
  fate: Fate;
  reason: string;
  detail: string | null;
  manualStep: string | null;
  sizeBytes: number | null;
  sensitive: boolean;
  canCopy: boolean;
}

export interface ScanProblem {
  path: string;
  message: string;
}

export interface ScanReport {
  createdAt: string;
  durationMs: number;
  systemDrive: string;
  suggestedDestination: string;
  items: ReportItem[];
  problems: ScanProblem[];
}

export interface ScanProgress {
  label: string;
  done: number;
  total: number;
}

export interface BackupProgress extends ScanProgress {
  copiedBytes: number;
  totalBytes: number;
}

export interface FailedCopy {
  title: string;
  message: string;
  files: string[];
  fileCount: number;
}

export interface BackupSummary {
  folder: string;
  copied: number;
  failed: FailedCopy[];
  cancelled: boolean;
}
