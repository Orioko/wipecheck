import { useState } from 'react';
import {
  checkCopyAgain,
  pickDriveFolder,
  pickItemFolder,
  runRestore,
  stopCopying,
  toMessage,
  unlockCopies,
} from '../lib/backend.ts';
import { pause } from '../lib/pause.ts';
import { addResults, canPutBack, forgetChanged, keepFiles, type RestoreResults } from '../lib/restore.ts';
import type { BackupProgress, Message, RestoreReport } from '../types.ts';
import { SHORTEST_COPY_MS, startCopying, type Copying } from './useBackup.ts';
import { useIdSet } from './useIdSet.ts';

export type RestoreRun =
  | { status: 'idle' }
  | ({ status: 'copying' | 'stopping' } & Copying)
  | { status: 'finished'; isStopped: boolean }
  | { status: 'failed'; message: Message };

export type Restore = ReturnType<typeof useRestore>;

/** Everything about one copy: what the user has ticked, how the return goes and what came out of it. */
export function useRestore(opened: RestoreReport, isInstalling: boolean) {
  const [report, setReport] = useState(opened);
  const [run, setRun] = useState<RestoreRun>({ status: 'idle' });
  const [results, setResults] = useState<RestoreResults>(new Map());
  const [replaced, setReplaced] = useState(opened.replaced);
  const unticked = useIdSet();
  const [isLooking, setIsLooking] = useState(false);
  const isBusy = run.status === 'copying' || run.status === 'stopping' || isLooking || isInstalling;
  const pending = report.items.filter((item) => !unticked.ids.has(item.id) && canPutBack(item, results));

  async function putBack(ids: string[], replaces: boolean): Promise<void> {
    setRun({ status: 'copying', ...startCopying(ids.length) });
    const showProgress = (progress: BackupProgress) =>
      setRun((current) => ({ status: current.status === 'stopping' ? 'stopping' : 'copying', ...progress }));
    try {
      const [summary] = await Promise.all([runRestore(ids, replaces, showProgress), pause(SHORTEST_COPY_MS)]);
      setResults((known) => addResults(known, summary));
      setReplaced((known) => [...known, ...summary.replaced]);
      setRun({ status: 'finished', isStopped: summary.cancelled });
    } catch (error) {
      setRun({ status: 'failed', message: toMessage(error) });
    }
  }

  function stop(): void {
    setRun((current) => (current.status === 'copying' ? { ...current, status: 'stopping' } : current));
    void stopCopying();
  }

  /** Until the answer comes, nothing may go to the places of the old report. */
  async function update(look: () => Promise<RestoreReport | null>): Promise<void> {
    setIsLooking(true);
    try {
      const next = await look();
      if (!next) return;
      setResults((known) => forgetChanged(known, report.items, next.items));
      setReport(next);
    } finally {
      setIsLooking(false);
    }
  }

  return {
    report,
    run,
    results,
    replaced,
    pending,
    isBusy,
    isInstalling,
    unticked: unticked.ids,
    tick: (ids: string[], isTicked: boolean) => unticked.toggle(ids, !isTicked),
    start: () => void putBack(pending.map((item) => item.id), false),
    replace: (id: string) => void putBack([id], true),
    keep: (id: string) => setResults((known) => keepFiles(known, id)),
    stop,
    moveDrive: (drive: string) => update(() => pickDriveFolder(drive)),
    moveItem: (id: string) => update(() => pickItemFolder(id)),
    unlock: (password: string) => update(() => unlockCopies(password)),
    checkAgain: () => update(checkCopyAgain),
  };
}
