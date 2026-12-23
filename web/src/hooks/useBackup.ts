import { useMemo, useState } from 'react';
import { useTranslation } from '../i18n/TranslationProvider.tsx';
import { runBackup, saveGuide, stopCopying, toMessage } from '../lib/backend.ts';
import { addSummary, hasFiles, joinCopies, NO_COPY, withoutIncomplete, type Copy } from '../lib/copy.ts';
import { composeGuide, type CopyOrder } from '../lib/guide.ts';
import { pause } from '../lib/pause.ts';
import type { BackupProgress, BackupSummary, Message } from '../types.ts';

/** There is no label until the first item starts. */
export type Copying = Omit<BackupProgress, 'label'> & { label: Message | null };

export const startCopying = (total: number): Copying => ({ label: null, done: 0, total, copiedBytes: 0, keptBytes: 0, totalBytes: 0 });

export type BackupState =
  | { status: 'idle' }
  | ({ status: 'copying' | 'stopping' } & Copying)
  | { status: 'finished'; summary: BackupSummary }
  | { status: 'failed'; message: Message };

export interface Backup {
  state: BackupState;
  isBusy: boolean;
  /** What was made now together with what earlier copies still have. */
  copy: Copy;
  /** Items of programs that are still open are copied too, but they do not count as saved. */
  start: (order: CopyOrder, destination: string, inUse: ReadonlySet<string>) => Promise<void>;
  stop: () => void;
  /** Replaces what is known about earlier copies. */
  recall: (earlier: Copy) => void;
  /** The next report has only the earlier copies. */
  startOver: (earlier: Copy) => void;
}

/** Long enough to notice that something was copied. */
export const SHORTEST_COPY_MS = 900;

export function useBackup(): Backup {
  const [state, setState] = useState<BackupState>({ status: 'idle' });
  const [earlier, setEarlier] = useState(NO_COPY);
  const [made, setMade] = useState(NO_COPY);

  const translator = useTranslation();

  /** The files are safe without the page too, so a failure here is not a failure of the copy. */
  async function addGuide(order: CopyOrder, summary: BackupSummary): Promise<boolean> {
    if (!hasFiles(summary)) return false;
    try {
      await saveGuide(summary.folder, translator.t('guide.open'), composeGuide(order, summary, translator));
      return true;
    } catch {
      return false;
    }
  }

  async function start(order: CopyOrder, destination: string, inUse: ReadonlySet<string>): Promise<void> {
    const ids = order.items.map(({ id }) => id);
    setState({ status: 'copying', ...startCopying(ids.length) });
    const showProgress = (progress: BackupProgress) =>
      setState((current) => ({ status: current.status === 'stopping' ? 'stopping' : 'copying', ...progress }));
    try {
      const [result] = await Promise.all([runBackup(ids, destination, showProgress), pause(SHORTEST_COPY_MS)]);
      const summary = withoutIncomplete(result, inUse);
      const hasGuide = await addGuide(order, summary);
      setMade((known) => addSummary(known, summary, destination, hasGuide));
      setState({ status: 'finished', summary });
    } catch (error) {
      setState({ status: 'failed', message: toMessage(error) });
    }
  }

  function stop(): void {
    setState((current) => (current.status === 'copying' ? { ...current, status: 'stopping' } : current));
    void stopCopying();
  }

  function startOver(copy: Copy): void {
    setState({ status: 'idle' });
    setEarlier(copy);
    setMade(NO_COPY);
  }

  return {
    state,
    isBusy: state.status === 'copying' || state.status === 'stopping',
    copy: useMemo(() => joinCopies(earlier, made), [earlier, made]),
    start,
    stop,
    recall: setEarlier,
    startOver,
  };
}
