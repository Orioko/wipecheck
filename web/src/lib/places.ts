import type { Fate, ReportItem } from '../types.ts';

export type Scenario = 'reinstall' | 'newPc';
export type Place = Fate | 'stays';
export type ItemsByPlace = Record<Place, ReportItem[]>;

const PLACES: Place[] = ['lost', 'cloud', 'redownload', 'stays'];

const driveOf = (path: string) => path.slice(0, 2).toUpperCase();

function placeOf(item: ReportItem, scenario: Scenario, systemDrive: string): Place {
  const survivesReinstall = item.category !== 'apps' && driveOf(item.path) !== systemDrive.toUpperCase();
  return scenario === 'reinstall' && survivesReinstall ? 'stays' : item.fate;
}

export function sortIntoPlaces(items: ReportItem[], scenario: Scenario, systemDrive: string): ItemsByPlace {
  const places: ItemsByPlace = { lost: [], cloud: [], redownload: [], stays: [] };
  for (const item of items) places[placeOf(item, scenario, systemDrive)].push(item);
  for (const place of PLACES) places[place].sort((left, right) => (right.sizeBytes ?? 0) - (left.sizeBytes ?? 0));
  return places;
}
