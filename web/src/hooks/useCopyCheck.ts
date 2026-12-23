import { useState } from 'react';
import { checkLastCopy, stopCopying, toMessage } from '../lib/backend.ts';
import { pause } from '../lib/pause.ts';
import type { BackupProgress, CopyCheck, Message } from '../types.ts';
import { SHORTEST_COPY_MS, startCopying, type Copying } from './useBackup.ts';

export type CheckRun =
  | { status: 'idle' }
  | ({ status: 'copying' | 'stopping' } & Copying)
  | { status: 'finished'; result: CopyCheck }
  | { status: 'failed'; message: Message };

/** Reads the files of the last copy again. */
export function useCopyCheck(onResult: (result: CopyCheck) => void) {
  const [run, setRun] = useState<CheckRun>({ status: 'idle' });

  async function start(): Promise<void> {
    setRun({ status: 'copying', ...startCopying(0) });
    const showProgress = (progress: BackupProgress) =>
      setRun((current) => ({ status: current.status === 'stopping' ? 'stopping' : 'copying', ...progress }));
    try {
      const [result] = await Promise.all([checkLastCopy(showProgress), pause(SHORTEST_COPY_MS)]);
      onResult(result);
      setRun({ status: 'finished', result });
    } catch (error) {
      setRun({ status: 'failed', message: toMessage(error) });
    }
  }

  function stop(): void {
    setRun((current) => (current.status === 'copying' ? { ...current, status: 'stopping' } : current));
    void stopCopying();
  }

  return {
    run,
    isBusy: run.status === 'copying' || run.status === 'stopping',
    start: () => void start(),
    stop,
    reset: () => setRun({ status: 'idle' }),
  };
}
