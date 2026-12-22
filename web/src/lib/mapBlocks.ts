import type { ReportItem } from '../types.ts';
import { PLACES, type ItemsByPlace, type Place } from './places.ts';

export interface MapBlock {
  key: string;
  place: Place;
  item: ReportItem;
}

const BYTES_PER_STEP = 16 * 1024 * 1024;

function blockCount(item: ReportItem): number {
  return 1 + Math.round(Math.log2(1 + (item.sizeBytes ?? 0) / BYTES_PER_STEP));
}

export function createMapBlocks(places: ItemsByPlace): MapBlock[] {
  return PLACES.flatMap((place) =>
    places[place].flatMap((item) =>
      Array.from({ length: blockCount(item) }, (_, index) => ({ key: `${item.id}-${index}`, place, item })),
    ),
  );
}
