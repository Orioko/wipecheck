import type { DriveChoice } from '../../../web/src/types.ts';

const GB = 1024 ** 3;

const drive = (changes: Partial<DriveChoice>): DriveChoice => ({
  root: 'C:\\',
  label: '',
  kind: 'fixed',
  isSystem: false,
  isPortable: false,
  isBesideWindows: false,
  freeBytes: 0,
  totalBytes: 0,
  ...changes,
});

export const SYSTEM_DRIVE = 'C:';

export const DRIVES: DriveChoice[] = [
  drive({ root: 'C:\\', label: 'Windows', isSystem: true, freeBytes: 118 * GB, totalBytes: 476 * GB }),
  drive({ root: 'D:\\', label: 'Data', freeBytes: 388 * GB, totalBytes: 931 * GB }),
  drive({ root: 'E:\\', label: 'USB', isPortable: true, freeBytes: 702 * GB, totalBytes: 931 * GB }),
];
