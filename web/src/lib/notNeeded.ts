import type { Message, MessageValue, ReportItem } from '../types.ts';

/** What an item was like when the user left it out. */
export interface LeftOut {
  /** The keys of the texts about it, without names, because the settings are not the place for them. */
  reason: string;
  /** Files, commits and whatever else the texts count. */
  counts: number[];
  bytes: number;
  changedAt: string | null;
}

/** By the id of the item. */
export type NotNeeded = Readonly<Record<string, LeftOut>>;

/** The size matters where nothing else tells of a change. Small changes happen all the time. */
const GROWTH = 1.25;
/** The data of an unknown program is often a cache, so it comes back only when it has become something else. */
const CACHE_GROWTH = 2;
const CACHE_BYTES = 10 * 1024 ** 2;

const isMessage = (value: MessageValue): value is Message => typeof value === 'object' && !Array.isArray(value);

function outline({ key, args = {} }: Message): { keys: string[]; counts: number[] } {
  const values = Object.values(args);
  const inside = values.flatMap((value) => (Array.isArray(value) ? value : [value]).filter(isMessage)).map(outline);
  return {
    keys: [key, ...inside.flatMap(({ keys }) => keys)],
    counts: [...values.filter((value) => typeof value === 'number'), ...inside.flatMap(({ counts }) => counts)],
  };
}

function describe({ reason, detail, sizeBytes, changedAt }: ReportItem): LeftOut {
  const outlines = [reason, detail].filter((text) => text !== null).map(outline);
  return {
    reason: outlines.flatMap(({ keys }) => keys).join(' '),
    counts: outlines.flatMap(({ counts }) => counts),
    bytes: sizeBytes ?? 0,
    changedAt,
  };
}

/** Only as long as nothing new is in the item. */
export function isNotNeeded(item: ReportItem, notNeeded: NotNeeded): boolean {
  const before = notNeeded[item.id];
  if (!before) return false;
  const now = describe(item);
  if (now.reason !== before.reason) return false;
  if (item.fate === 'unknown') return now.bytes <= before.bytes * CACHE_GROWTH + CACHE_BYTES;
  const hasMore = now.counts.some((count, index) => count > (before.counts[index] ?? 0));
  const isNewer = (now.changedAt ?? '') > (before.changedAt ?? '');
  return !hasMore && !isNewer && now.bytes <= before.bytes * GROWTH;
}

export const leaveOut = (notNeeded: NotNeeded, items: ReportItem[]): NotNeeded => ({
  ...notNeeded,
  ...Object.fromEntries(items.map((item) => [item.id, describe(item)])),
});

export function takeBack(notNeeded: NotNeeded, items: ReportItem[]): NotNeeded {
  const ids = new Set(items.map(({ id }) => id));
  return Object.fromEntries(Object.entries(notNeeded).filter(([id]) => !ids.has(id)));
}
