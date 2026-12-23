import { useState } from 'react';
import { unlockLastCopy } from '../lib/backend.ts';
import { toCopy } from '../lib/comparison.ts';
import type { Comparison, CopyCheck, ScanReport } from '../types.ts';
import type { Backup } from './useBackup.ts';
import { useCopyCheck } from './useCopyCheck.ts';

export type LastCopy = ReturnType<typeof useLastCopy>;

type Compared = Pick<ScanReport, 'comparison' | 'items'>;

/** What the copies from before the scan have, and whether their files are still good. A stopped scan changes nothing. */
export function useLastCopy(backup: Backup) {
  const [{ comparison, items }, setCompared] = useState<Compared>({ comparison: null, items: [] });
  const [isUnlocking, setIsUnlocking] = useState(false);
  const check = useCopyCheck(({ badItems }: CopyCheck) => {
    if (comparison) recall({ ...comparison, damaged: badItems });
  });

  function recall(next: Comparison): void {
    setCompared({ comparison: next, items });
    backup.recall(toCopy(next, items));
  }

  /** The password can show more items that are saved, and nobody has read their files yet. */
  async function unlock(password: string): Promise<void> {
    setIsUnlocking(true);
    try {
      recall(await unlockLastCopy(password));
      check.reset();
    } finally {
      setIsUnlocking(false);
    }
  }

  function startOver(report: Compared): void {
    setCompared(report);
    check.reset();
    backup.startOver(toCopy(report.comparison, report.items));
  }

  return { comparison, check, unlock, startOver, isBusy: check.isBusy || isUnlocking };
}
