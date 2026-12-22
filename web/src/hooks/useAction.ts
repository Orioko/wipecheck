import { useState } from 'react';
import { toMessage } from '../lib/backend.ts';
import type { Message } from '../types.ts';

/** Runs what a button does and keeps the reason if it did not work. */
export function useAction(action: () => Promise<unknown>) {
  const [error, setError] = useState<Message | null>(null);
  function run(): void {
    action().then(
      () => setError(null),
      (reason: unknown) => setError(toMessage(reason)),
    );
  }
  return { run, error };
}
