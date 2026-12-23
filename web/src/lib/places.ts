import type { Fate, ReportItem, ScanReport } from '../types.ts';
import { isWholeCloud } from './uploads.ts';

export type Scenario = 'reinstall' | 'newPc';
export type Place = Fate | 'stays';
export type ItemsByPlace = Record<Place, ReportItem[]>;

const PLACES: Place[] = ['lost', 'cloud', 'redownload', 'stays', 'unknown'];

const driveOf = (path: string) => path.slice(0, 2).toUpperCase();

function placeOf(item: ReportItem, scenario: Scenario, systemDrive: string): Place {
  /* What has no place on a drive, such as a key that only Windows knows, goes away together with Windows. */
  const survivesReinstall = item.path !== '' && driveOf(item.path) !== systemDrive.toUpperCase();
  return scenario === 'reinstall' && survivesReinstall && !isWholeCloud(item) ? 'stays' : item.fate;
}

export function sortIntoPlaces(items: ReportItem[], scenario: Scenario, systemDrive: string): ItemsByPlace {
  const places: ItemsByPlace = { lost: [], cloud: [], redownload: [], stays: [], unknown: [] };
  for (const item of items) places[placeOf(item, scenario, systemDrive)].push(item);
  for (const place of PLACES) places[place].sort((left, right) => (right.sizeBytes ?? 0) - (left.sizeBytes ?? 0));
  places.unknown.sort((left, right) => (right.changedAt ?? '').localeCompare(left.changedAt ?? ''));
  return places;
}

/** Why items on other drives may not survive a reinstall after all. */
export function findDiskRisk(
  stays: ReportItem[],
  { besideWindows, unknownDisks }: Pick<ScanReport, 'besideWindows' | 'unknownDisks'>,
): 'placeNote.staysBeside' | 'placeNote.staysUnknown' | null {
  const isOnAny = (drives: string[]) => stays.some(({ path }) => drives.includes(driveOf(path)));
  if (isOnAny(besideWindows.map(({ drive }) => drive))) return 'placeNote.staysBeside';
  return isOnAny(unknownDisks) ? 'placeNote.staysUnknown' : null;
}
