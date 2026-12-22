import { useCallback, useState } from 'react';
import { runBackup, stopBackup, toMessage } from '../lib/backend.ts';
import { addSummary, NO_COPY, withoutIncomplete, type Copy } from '../lib/copy.ts';
import { pause } from '../lib/pause.ts';
import type { BackupProgress, BackupSummary, Message } from '../types.ts';

/** There is no label until the first item starts. */
type Copying = Omit<BackupProgress, 'label'> & { label: Message | null };

export type BackupState =
  | { status: 'idle' }
  | ({ status: 'copying' | 'stopping' } & Copying)
  | { status: 'finished'; summary: BackupSummary }
  | { status: 'failed'; message: Message };

export interface Backup {
  state: BackupState;
  isBusy: boolean;
  copy: Copy;
  /** Items of programs that are still open are copied too, but they do not count as saved. */
  start: (ids: string[], destination: string, inUse: ReadonlySet<string>) => Promise<void>;
  stop: () => void;
}

/** Long enough to notice that something was copied. */
const SHORTEST_COPY_MS = 900;

export function useBackup(): Backup {
  const [state, setState] = useState<BackupState>({ status: 'idle' });
  const [copy, setCopy] = useState(NO_COPY);

  const start = useCallback(async (ids: string[], destination: string, inUse: ReadonlySet<string>) => {
    setState({ status: 'copying', label: null, done: 0, total: ids.length, copiedBytes: 0, totalBytes: 0 });
    const showProgress = (progress: BackupProgress) =>
      setState((current) => ({ status: current.status === 'stopping' ? 'stopping' : 'copying', ...progress }));
    try {
      const [result] = await Promise.all([runBackup(ids, destination, showProgress), pause(SHORTEST_COPY_MS)]);
      const summary = withoutIncomplete(result, inUse);
      setCopy((known) => addSummary(known, summary, destination));
      setState({ status: 'finished', summary });
    } catch (error) {
      setState({ status: 'failed', message: toMessage(error) });
    }
  }, []);

  const stop = useCallback(() => {
    setState((current) => (current.status === 'copying' ? { ...current, status: 'stopping' } : current));
    void stopBackup();
  }, []);

  return { state, isBusy: state.status === 'copying' || state.status === 'stopping', copy, start, stop };
}
