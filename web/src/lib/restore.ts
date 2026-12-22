import type { DifferentFiles, FailedItem, RestoreItem, RestoreReport, RestoreSummary } from '../types.ts';

/** What came out of an attempt to put an item back. */
export interface RestoreResult {
  isReturned: boolean;
  /** The PC has other files with the same names, and they were left alone. */
  different: DifferentFiles | null;
  /** The user has decided for the files on the PC. */
  isKept: boolean;
  failure: FailedItem | null;
}

export type RestoreResults = ReadonlyMap<string, RestoreResult>;

/**
 * - `ready`: can be put back now.
 * - `attention`: the user has to do or decide something.
 * - `partly`: everything that the copy has is back, but the copy lacks something.
 */
export type RestoreState = 'ready' | 'attention' | 'partly' | 'returned' | 'kept';

export function stateOf(item: RestoreItem, results: RestoreResults): RestoreState {
  const result = results.get(item.id);
  if (result?.isReturned) return item.isComplete ? 'returned' : 'partly';
  if (result?.different && !result.isKept) return 'attention';
  if (result?.failure) return result.failure.isFinal ? 'partly' : 'attention';
  if (result?.isKept) return 'kept';
  return item.obstacle ? 'attention' : 'ready';
}

export const isSettled = (state: RestoreState) => state !== 'ready' && state !== 'attention';

/** Another attempt helps after a failure, but not against files that differ. */
export const canPutBack = (item: RestoreItem, results: RestoreResults) =>
  !item.obstacle && (stateOf(item, results) === 'ready' || results.get(item.id)?.failure?.isFinal === false);

/** Items that a stopped attempt has not reached keep what is known about them. */
export function addResults(results: RestoreResults, { returned, different, failed }: RestoreSummary): RestoreResults {
  const next = new Map(results);
  const done = new Set(returned);
  for (const id of new Set([...returned, ...different.map((item) => item.id), ...failed.map((item) => item.id)])) {
    next.set(id, {
      isReturned: done.has(id),
      different: different.find((item) => item.id === id) ?? null,
      isKept: false,
      failure: failed.find((item) => item.id === id) ?? null,
    });
  }
  return next;
}

export function keepFiles(results: RestoreResults, id: string): RestoreResults {
  const result = results.get(id);
  return result ? new Map(results).set(id, { ...result, isKept: true }) : results;
}

/** The same place and the same files. A copy that was just opened can have a newer version or what was missing before. */
const isSameJob = (one: RestoreItem, other: RestoreItem) =>
  one.path === other.path &&
  one.copiedAt === other.copiedAt &&
  one.sizeBytes === other.sizeBytes &&
  one.olderFiles === other.olderFiles &&
  one.isComplete === other.isComplete;

/** What came out for an item says nothing any more once its files go to another folder or come from another copy. */
export function forgetChanged(results: RestoreResults, before: RestoreItem[], after: RestoreItem[]): RestoreResults {
  const known = new Map(before.map((item) => [item.id, item]));
  const isKnown = (item: RestoreItem) => known.has(item.id) && isSameJob(known.get(item.id)!, item);
  const unchanged = new Set(after.filter(isKnown).map((item) => item.id));
  return new Map([...results].filter(([id]) => unchanged.has(id)));
}

/** Items that are not completely in the copy, or not at all. */
export const countLacking = ({ items, absent }: RestoreReport, results: RestoreResults) =>
  absent.length + items.filter((item) => !item.isComplete || results.get(item.id)?.failure?.isFinal).length;
