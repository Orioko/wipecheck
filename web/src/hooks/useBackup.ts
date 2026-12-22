import { useCallback, useState } from 'react';
import { runBackup, stopBackup } from '../lib/backend.ts';
import type { BackupProgress, BackupSummary } from '../types.ts';

export type BackupState =
  | { status: 'idle' }
  | ({ status: 'copying' } & BackupProgress)
  | ({ status: 'stopping' } & BackupProgress)
  | { status: 'finished'; summary: BackupSummary }
  | { status: 'failed'; message: string };

export interface Backup {
  state: BackupState;
  isBusy: boolean;
  start: (ids: string[], destination: string) => Promise<void>;
  stop: () => void;
  reset: () => void;
}

export function useBackup(): Backup {
  const [state, setState] = useState<BackupState>({ status: 'idle' });

  const start = useCallback(async (ids: string[], destination: string) => {
    setState({ status: 'copying', label: 'Checking the folder', done: 0, total: ids.length, copiedBytes: 0, totalBytes: 0 });
    const showProgress = (progress: BackupProgress) =>
      setState((current) => ({ status: current.status === 'stopping' ? 'stopping' : 'copying', ...progress }));
    try {
      setState({ status: 'finished', summary: await runBackup(ids, destination, showProgress) });
    } catch (error) {
      setState({ status: 'failed', message: String(error) });
    }
  }, []);

  const stop = useCallback(() => {
    setState((current) => (current.status === 'copying' ? { ...current, status: 'stopping' } : current));
    void stopBackup();
  }, []);

  const reset = useCallback(() => setState({ status: 'idle' }), []);

  return { state, isBusy: state.status === 'copying' || state.status === 'stopping', start, stop, reset };
}
