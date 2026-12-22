import type { DriveChoice } from '../types.ts';
import type { Scenario } from './places.ts';

/** The name that the program gives to the folder on another drive. */
export const COPIES_FOLDER = 'wipecheck-backup';
const GOOGLE_DRIVE = 'Google Drive';

export const folderOn = (drive: DriveChoice) => `${drive.root}${COPIES_FOLDER}`;

/** The drive with Windows is either wiped or left behind, so a copy on it is no copy. */
export const isUnsafe = (destination: string, systemDrive: string) =>
  destination !== '' && destination.toUpperCase().startsWith(systemDrive.toUpperCase());

export const driveOf = (folder: string, drives: DriveChoice[]) =>
  drives.find((drive) => folder.toUpperCase().startsWith(drive.root.toUpperCase()));

/** Only the letter of a drive is short enough for a button. */
export const letterOf = (folder: string) => folder.match(/^[A-Z]:/i)?.[0] ?? null;

export const leavesWithUser = ({ isPortable, kind }: DriveChoice) => isPortable || kind === 'network';

const canHold = (drive: DriveChoice, neededBytes: number) =>
  !drive.isSystem && drive.label !== GOOGLE_DRIVE && drive.freeBytes > neededBytes;

/** Windows Setup can delete all partitions of a disk, and then the drives next to Windows are gone as well. */
const survives = (drive: DriveChoice, scenario: Scenario) =>
  scenario === 'reinstall' ? drive.isBesideWindows === false : leavesWithUser(drive);

/** Without a drive that is certainly safe the user has to choose. */
export function suggestDrive(drives: DriveChoice[], scenario: Scenario, neededBytes: number): DriveChoice | undefined {
  return drives
    .filter((drive) => canHold(drive, neededBytes) && survives(drive, scenario))
    .toSorted((left, right) => right.freeBytes - left.freeBytes)[0];
}

/** The best drive comes first, and drives that cannot take the copy come last. */
export function sortDrives(drives: DriveChoice[], suggested: DriveChoice | undefined, neededBytes: number): DriveChoice[] {
  const rank = (drive: DriveChoice) => {
    if (drive.root === suggested?.root) return 0;
    if (drive.isSystem) return 3;
    return canHold(drive, neededBytes) ? 1 : 2;
  };
  return drives.toSorted((left, right) => rank(left) - rank(right));
}
