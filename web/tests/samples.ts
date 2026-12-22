import type { DriveChoice, ReportItem } from '../src/types.ts';

const GB = 1024 ** 3;

export const sampleDrive = (changes: Partial<DriveChoice>): DriveChoice => ({
  root: 'D:\\',
  label: '',
  kind: 'fixed',
  isSystem: false,
  isPortable: false,
  isBesideWindows: false,
  freeBytes: 100 * GB,
  totalBytes: 500 * GB,
  ...changes,
});

export const sampleItem = (changes: Partial<ReportItem>): ReportItem => ({
  id: changes.path ?? 'item',
  category: 'files',
  title: { key: 'documents' },
  titleIsPrivate: false,
  path: 'C:\\Users\\sam\\Documents',
  fate: 'lost',
  reason: { key: 'files', args: { count: 3 } },
  detail: null,
  sizeBytes: 10,
  changedAt: null,
  sensitive: false,
  manualStep: null,
  canCopy: true,
  ...changes,
});
