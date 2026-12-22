import type { DriveChoice } from '../types.ts';

const isSame = (left: string, right: string) => left.toLowerCase() === right.toLowerCase();

export const isSkipped = (skipped: string[], folder: string) => skipped.some((other) => isSame(other, folder));

export const withoutFolder = (skipped: string[], folder: string) => skipped.filter((other) => !isSame(other, folder));

/** The drive with Windows is the one that gets wiped, so it cannot be skipped as a whole. */
export function withFolder(skipped: string[], folder: string, drives: DriveChoice[]): string[] {
  const isSystemDrive = drives.some((drive) => drive.isSystem && isSame(drive.root, folder));
  return isSystemDrive || isSkipped(skipped, folder) ? skipped : [...skipped, folder];
}

/** Drives have their own checkboxes. A drive that is not connected now stays on the list of folders. */
export const foldersOnly = (skipped: string[], drives: DriveChoice[]) =>
  skipped.filter((folder) => !drives.some((drive) => isSame(drive.root, folder)));
