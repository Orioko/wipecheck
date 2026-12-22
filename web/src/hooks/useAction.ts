import { useState } from 'react';
import { toMessage } from '../lib/backend.ts';
import type { Message } from '../types.ts';

/** Runs what a button does and keeps the reason if it did not work. */
export function useAction<Input extends unknown[]>(action: (...input: Input) => Promise<unknown>) {
  const [error, setError] = useState<Message | null>(null);
  function run(...input: Input): void {
    action(...input).then(
      () => setError(null),
      (reason: unknown) => setError(toMessage(reason)),
    );
  }
  return { run, error };
}
