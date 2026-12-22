import type { RestoreRun } from '../hooks/useRestore.ts';
import type { Category, RestoreReport } from '../types.ts';
import { groupByCategory } from './categories.ts';
import { canPutBack, countLacking, isSettled, stateOf, type RestoreResults } from './restore.ts';

/**
 * - `asking`: nothing has been put back yet.
 * - `working`: files are on their way.
 * - `waiting`: some items need the user.
 * - `stopped`: some items are left, and the common button puts them back.
 * - `ticked`: everything that was ticked is back, and there is more in the copy or in one that is still locked.
 * - `settled`: the rest is back, and the user has kept some files of the PC.
 * - `emptied`: everything that the copy has is back, but it does not have everything.
 * - `complete`: everything is back.
 */
export type RestoreStage = 'asking' | 'working' | 'waiting' | 'stopped' | 'ticked' | 'settled' | 'emptied' | 'complete';

export interface RestoreProgress {
  stage: RestoreStage;
  done: number;
  total: number;
  /** The first card that needs the user. */
  waitingIn: Category | null;
  kept: number;
  lacking: number;
}

interface Known {
  report: RestoreReport;
  results: RestoreResults;
  unticked: ReadonlySet<string>;
  run: Pick<RestoreRun, 'status'>;
}

export function describeRestore({ report, results, unticked, run }: Known): RestoreProgress {
  const needsUser = (item: RestoreReport['items'][number]) => stateOf(item, results) === 'attention';
  const wanted = report.items.filter((item) => needsUser(item) || results.has(item.id) || !unticked.has(item.id));
  const done = wanted.filter((item) => isSettled(stateOf(item, results))).length;
  const waitingIn = groupByCategory(report.items).find((group) => group.items.some(needsUser))?.id ?? null;
  const kept = report.items.filter((item) => stateOf(item, results) === 'kept').length;
  const lacking = countLacking(report, results);

  function findStage(): RestoreStage {
    if (run.status === 'copying' || run.status === 'stopping') return 'working';
    if (results.size === 0) return 'asking';
    if (waitingIn) return 'waiting';
    if (done < wanted.length) return 'stopped';
    if (report.lockedCopies > 0 || report.items.some((item) => canPutBack(item, results))) return 'ticked';
    if (kept > 0) return 'settled';
    return lacking > 0 ? 'emptied' : 'complete';
  }

  return { stage: findStage(), done, total: wanted.length, waitingIn, kept, lacking };
}
