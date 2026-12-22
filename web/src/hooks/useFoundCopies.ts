import { useCallback, useState } from 'react';
import { findCopies } from '../lib/backend.ts';
import type { FoundCopy } from '../types.ts';
import { useRefresh } from './useRefresh.ts';

/** Copies on the drives of this PC, the newest first. `null` until the first answer. */
export function useFoundCopies(isWaiting = false): FoundCopy[] | null {
  const [copies, setCopies] = useState<FoundCopy[] | null>(null);
  const refresh = useCallback(() => {
    findCopies().then(setCopies, () => setCopies((known) => known ?? []));
  }, []);
  useRefresh(refresh, isWaiting && copies?.length === 0);
  return copies;
}
