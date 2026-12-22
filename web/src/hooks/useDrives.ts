import { useCallback, useState } from 'react';
import { listDrives } from '../lib/backend.ts';
import type { DriveChoice } from '../types.ts';
import { useRefresh } from './useRefresh.ts';

export interface Drives {
  drives: DriveChoice[];
  isLoading: boolean;
}

export function useDrives(isNewExpected: (known: DriveChoice[]) => boolean): Drives {
  const [drives, setDrives] = useState<DriveChoice[] | null>(null);
  const refresh = useCallback(() => {
    listDrives().then(setDrives, () => setDrives((known) => known ?? []));
  }, []);
  useRefresh(refresh, isNewExpected(drives ?? []));
  return { drives: drives ?? [], isLoading: drives === null };
}
