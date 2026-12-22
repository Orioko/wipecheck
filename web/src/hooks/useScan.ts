import { startTransition, useCallback, useState } from 'react';
import type { MessageKey } from '../i18n/locales.ts';
import { runScan, toMessage } from '../lib/backend.ts';
import { pause } from '../lib/pause.ts';
import type { Message, ScanProgress, ScanReport } from '../types.ts';

export type Stage =
  | { name: 'start'; error: Message | null }
  /** The report is there for a moment before it opens. */
  | { name: 'scanning'; report: ScanReport | null }
  | { name: 'report'; report: ScanReport };

export interface ScanState extends ScanProgress {
  checked: ReadonlySet<MessageKey>;
}

const FIRST_STEP: ScanState = { label: { key: 'checkDrives' }, done: 0, total: 1, checked: new Set() };

/** A small PC is scanned in a blink, and a screen that only flashes looks like a mistake. */
const SHORTEST_SCAN_MS = 1600;
const RESULT_MS = 1300;

export function useScan() {
  const [stage, setStage] = useState<Stage>({ name: 'start', error: null });
  const [progress, setProgress] = useState(FIRST_STEP);

  const start = useCallback(async () => {
    const showProgress = (step: ScanProgress) =>
      setProgress(({ checked }) => ({
        ...step,
        checked: step.done > 0 ? new Set([...checked, step.label.key]) : checked,
      }));

    setProgress(FIRST_STEP);
    startTransition(() => setStage({ name: 'scanning', report: null }));
    try {
      const [report] = await Promise.all([runScan(showProgress), pause(SHORTEST_SCAN_MS)]);
      setStage({ name: 'scanning', report });
      await pause(RESULT_MS);
      startTransition(() => setStage({ name: 'report', report }));
    } catch (error) {
      startTransition(() => setStage({ name: 'start', error: toMessage(error) }));
    }
  }, []);

  return { stage, progress, start };
}
