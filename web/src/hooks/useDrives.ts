import { useCallback, useEffect, useState } from 'react';
import { listDrives } from '../lib/backend.ts';
import type { DriveChoice } from '../types.ts';

const WATCH_MS = 3000;

export interface Drives {
  drives: DriveChoice[];
  isLoading: boolean;
}

/** Reads the drives again when the user returns to the window, and all the time while a new drive is expected. */
export function useDrives(isNewExpected: (known: DriveChoice[]) => boolean): Drives {
  const [drives, setDrives] = useState<DriveChoice[] | null>(null);
  const isWatching = isNewExpected(drives ?? []);
  const refresh = useCallback(() => {
    listDrives().then(setDrives, () => setDrives((known) => known ?? []));
  }, []);

  useEffect(() => {
    refresh();
    addEventListener('focus', refresh);
    return () => removeEventListener('focus', refresh);
  }, [refresh]);

  useEffect(() => {
    if (!isWatching) return;
    const timer = setInterval(refresh, WATCH_MS);
    return () => clearInterval(timer);
  }, [isWatching, refresh]);

  return { drives: drives ?? [], isLoading: drives === null };
}
