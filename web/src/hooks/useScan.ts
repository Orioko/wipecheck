import { startTransition, useState } from 'react';
import type { MessageKey } from '../i18n/locales.ts';
import { runScan, stopScan, toMessage } from '../lib/backend.ts';
import { pause } from '../lib/pause.ts';
import type { Message, ScanProgress, ScanReport } from '../types.ts';

export type Stage =
  | { name: 'start'; error: Message | null }
  /** The report is there for a moment before it opens. By then there is nothing left to stop. */
  | { name: 'scanning'; report: ScanReport | null; canStop: boolean }
  | { name: 'report'; report: ScanReport };

export interface ScanState extends ScanProgress {
  checked: ReadonlySet<MessageKey>;
}

const FIRST_STEP: ScanState = { label: { key: 'checkDrives' }, done: 0, total: 1, checked: new Set() };

/** A small PC is scanned in a blink, and a screen that only flashes looks like a mistake. */
const SHORTEST_SCAN_MS = 1600;
const RESULT_MS = 1300;

/** `onReport` runs before a new report opens. A stopped scan brings back the screen from which it was started. */
export function useScan(onReport: (report: ScanReport) => void) {
  const [stage, setStage] = useState<Stage>({ name: 'start', error: null });
  const [progress, setProgress] = useState(FIRST_STEP);

  async function start(): Promise<void> {
    const showProgress = (step: ScanProgress) =>
      setProgress(({ checked }) => ({
        ...step,
        checked: step.done > 0 ? new Set([...checked, step.label.key]) : checked,
      }));

    setProgress(FIRST_STEP);
    startTransition(() => setStage({ name: 'scanning', report: null, canStop: true }));
    const shortest = pause(SHORTEST_SCAN_MS);
    try {
      const report = await runScan(showProgress);
      if (!report) {
        startTransition(() => setStage(stage));
        return;
      }
      setStage({ name: 'scanning', report: null, canStop: false });
      await shortest;
      setStage({ name: 'scanning', report, canStop: false });
      await pause(RESULT_MS);
      onReport(report);
      startTransition(() => setStage({ name: 'report', report }));
    } catch (error) {
      startTransition(() => setStage({ name: 'start', error: toMessage(error) }));
    }
  }

  function stop(): void {
    setStage((current) => (current.name === 'scanning' ? { ...current, canStop: false } : current));
    void stopScan();
  }

  return { stage, progress, start, stop };
}
