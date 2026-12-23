import type { Comparison, ReportItem } from '../types.ts';
import { NO_COPY, type Copy } from './copy.ts';

export interface ComparisonCounts {
  same: number;
  /** In the copy, but in another state. */
  changed: number;
  /** Their files in the copy are no longer what was written. */
  damaged: number;
  missing: number;
}

const isOpen = (item: ReportItem) => item.manualStep?.key === 'closeAppHint';

/** What the earlier copies count for. An open program can still write to its files, so they have to be copied again. */
export function toCopy(comparison: Comparison | null, items: ReportItem[]): Copy {
  if (!comparison) return NO_COPY;
  const doubtful = new Set([...comparison.damaged, ...items.filter(isOpen).map(({ id }) => id)]);
  const { folders, links } = comparison;
  return { saved: new Set(comparison.saved.filter((id) => !doubtful.has(id))), folders, links };
}

/** `saved` is what the earlier copies count for. */
export function countItems(comparison: Comparison, lost: ReportItem[], saved: ReadonlySet<string>): ComparisonCounts {
  const damaged = new Set(comparison.damaged);
  const known = new Set([...comparison.saved, ...comparison.changed.map(({ id }) => id)]);
  const counts = { same: 0, changed: 0, damaged: 0, missing: 0 };
  for (const { id, canCopy } of lost) {
    if (!canCopy) continue;
    if (saved.has(id)) counts.same += 1;
    else if (damaged.has(id)) counts.damaged += 1;
    else if (known.has(id)) counts.changed += 1;
    else counts.missing += 1;
  }
  return counts;
}

/** How many files of an item are not the same as in the copy. */
export const countChangedFiles = (comparison: Comparison | null): ReadonlyMap<string, number> =>
  new Map(comparison?.changed.map(({ id, fileCount }) => [id, fileCount]));
