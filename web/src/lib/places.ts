import type { Fate, ReportItem, ScanReport } from '../types.ts';
import { isNotNeeded, type NotNeeded } from './notNeeded.ts';
import { isWholeCloud } from './uploads.ts';

export type Scenario = 'reinstall' | 'newPc';
/** `small` is the data of unknown programs that goes into the copy without a question. */
export type Place = Fate | 'small' | 'stays' | 'notNeeded';
export type ItemsByPlace = Record<Place, ReportItem[]>;

const PLACES: Place[] = ['lost', 'cloud', 'redownload', 'stays', 'unknown', 'small', 'notNeeded'];

/** A hundred programs of this size take less space than one film. */
const SMALL_BYTES = 10 * 1024 ** 2;

const driveOf = (path: string) => path.slice(0, 2).toUpperCase();

/** What decides about the place of an item besides the item itself. */
export interface Decisions {
  scenario: Scenario;
  systemDrive: string;
  notNeeded: NotNeeded;
}

function placeOf(item: ReportItem, { scenario, systemDrive, notNeeded }: Decisions): Place {
  /* What has no place on a drive, such as a key that only Windows knows, goes away together with Windows. */
  const survivesReinstall = item.path !== '' && driveOf(item.path) !== systemDrive.toUpperCase();
  if (scenario === 'reinstall' && survivesReinstall && !isWholeCloud(item)) return 'stays';
  if (item.fate !== 'lost' && item.fate !== 'unknown') return item.fate;
  if (isNotNeeded(item, notNeeded)) return 'notNeeded';
  const isSmall = item.fate === 'unknown' && item.sizeBytes !== null && item.sizeBytes <= SMALL_BYTES;
  return isSmall ? 'small' : item.fate;
}

export function sortIntoPlaces(items: ReportItem[], decisions: Decisions): ItemsByPlace {
  const places: ItemsByPlace = { lost: [], cloud: [], redownload: [], stays: [], unknown: [], small: [], notNeeded: [] };
  for (const item of items) places[placeOf(item, decisions)].push(item);
  for (const place of PLACES) places[place].sort((left, right) => (right.sizeBytes ?? 0) - (left.sizeBytes ?? 0));
  for (const place of [places.unknown, places.small]) {
    place.sort((left, right) => (right.changedAt ?? '').localeCompare(left.changedAt ?? ''));
  }
  return places;
}

/** What goes into the copy unless the user decides otherwise. */
export const listForCopy = ({ lost, small }: ItemsByPlace) => [...lost, ...small].filter((item) => item.canCopy);

/** Why items on other drives may not survive a reinstall after all. */
export function findDiskRisk(
  stays: ReportItem[],
  { besideWindows, unknownDisks }: Pick<ScanReport, 'besideWindows' | 'unknownDisks'>,
): 'placeNote.staysBeside' | 'placeNote.staysUnknown' | null {
  const isOnAny = (drives: string[]) => stays.some(({ path }) => drives.includes(driveOf(path)));
  if (isOnAny(besideWindows.map(({ drive }) => drive))) return 'placeNote.staysBeside';
  return isOnAny(unknownDisks) ? 'placeNote.staysUnknown' : null;
}
