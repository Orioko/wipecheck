import { useState } from 'react';
import { runInstall, stopCopying, toMessage } from '../lib/backend.ts';
import { addOutcome, type InstallOutcomes } from '../lib/programs.ts';
import type { Message } from '../types.ts';

export type InstallRun =
  | { status: 'idle' }
  | { status: 'installing' | 'stopping'; ids: string[] }
  | { status: 'finished' }
  | { status: 'failed'; message: Message };

export type Install = ReturnType<typeof useInstall>;

/** Installs programs one after another and keeps what came out of it. */
export function useInstall() {
  const [run, setRun] = useState<InstallRun>({ status: 'idle' });
  const [outcomes, setOutcomes] = useState<InstallOutcomes>(new Map());

  async function start(ids: string[]): Promise<void> {
    setOutcomes((known) => new Map([...known].filter(([id]) => !ids.includes(id))));
    setRun({ status: 'installing', ids });
    try {
      await runInstall(ids, (progress) => setOutcomes((known) => addOutcome(known, progress)));
      setRun({ status: 'finished' });
    } catch (error) {
      /* The program that was about to be installed is not being installed any more. */
      setOutcomes((known) => new Map([...known].filter(([, outcome]) => outcome)));
      setRun({ status: 'failed', message: toMessage(error) });
    }
  }

  function stop(): void {
    setRun((current) => (current.status === 'installing' ? { ...current, status: 'stopping' } : current));
    void stopCopying();
  }

  return { run, outcomes, isRunning: run.status === 'installing' || run.status === 'stopping', start, stop };
}
