import { useCallback, useState } from 'react';
import { runBackup } from '../lib/backend.ts';
import type { BackupSummary, Progress } from '../types.ts';

export type BackupState =
  | { status: 'idle' }
  | ({ status: 'copying' } & Progress)
  | { status: 'finished'; summary: BackupSummary }
  | { status: 'failed'; message: string };

export function useBackup() {
  const [state, setState] = useState<BackupState>({ status: 'idle' });

  const start = useCallback(async (ids: string[], destination: string) => {
    setState({ status: 'copying', label: 'Checking the folder', done: 0, total: ids.length });
    try {
      const summary = await runBackup(ids, destination, (progress) => setState({ status: 'copying', ...progress }));
      setState({ status: 'finished', summary });
    } catch (error) {
      setState({ status: 'failed', message: String(error) });
    }
  }, []);

  const reset = useCallback(() => setState({ status: 'idle' }), []);

  return { state, start, reset };
}
