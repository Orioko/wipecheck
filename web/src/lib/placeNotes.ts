import type { InterfaceKey } from '../i18n/locales.ts';
import type { ScanReport } from '../types.ts';
import { findDiskRisk, type ItemsByPlace, type Place } from './places.ts';

export type SafePlace = Exclude<Place, 'lost' | 'unknown' | 'small' | 'notNeeded'>;

export const SAFE_PLACES: SafePlace[] = ['stays', 'cloud', 'redownload'];

/** Why the items of a place should not get lost, and whether that is certain. */
export function explainPlace(
  place: SafePlace,
  places: ItemsByPlace,
  report: Pick<ScanReport, 'besideWindows' | 'unknownDisks'>,
): { note: InterfaceKey; isRisky: boolean } {
  const risk = place === 'stays' ? findDiskRisk(places.stays, report) : null;
  return { note: risk ?? `placeNote.${place}`, isRisky: risk !== null };
}
