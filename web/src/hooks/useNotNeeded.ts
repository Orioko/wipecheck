import { useCallback, useMemo, useState } from 'react';
import { flushSync } from 'react-dom';
import { leaveOut, takeBack } from '../lib/notNeeded.ts';
import type { ItemsByPlace } from '../lib/places.ts';
import { foldAway, welcomeBack } from '../lib/rowMotion.ts';
import { useSettings } from '../settings/SettingsProvider.tsx';
import type { ReportItem } from '../types.ts';

export interface NotNeededState {
  /** Would be lost, so the user can decide that this is fine. */
  open: ReadonlySet<string>;
  /** The user has decided so. */
  decided: ReadonlySet<string>;
  leaveOut: (items: ReportItem[]) => void;
  takeBack: (items: ReportItem[]) => void;
  /** What was left out since the note about it appeared. It can be brought back at once. */
  latest: ReportItem[];
  forgetLatest: () => void;
}

const idsOf = (items: ReportItem[]) => items.map(({ id }) => id);

/** What the user does not need. The settings remember it for the next scans. */
export function useNotNeeded(places: ItemsByPlace): NotNeededState {
  const { change } = useSettings();
  const [latest, setLatest] = useState<ReportItem[]>([]);
  const open = useMemo(() => new Set(idsOf([...places.lost, ...places.unknown, ...places.small])), [places]);
  const decided = useMemo(() => new Set(idsOf(places.notNeeded)), [places]);
  const forgetLatest = useCallback(() => setLatest([]), []);

  async function leave(items: ReportItem[]): Promise<void> {
    await foldAway(idsOf(items));
    change(({ notNeeded }) => ({ notNeeded: leaveOut(notNeeded, items) }));
    setLatest((current) => [...current, ...items]);
  }

  async function bringBack(items: ReportItem[]): Promise<void> {
    await foldAway(idsOf(items));
    /* Only what is on the page again can be shown. */
    flushSync(() => {
      change(({ notNeeded }) => ({ notNeeded: takeBack(notNeeded, items) }));
      setLatest([]);
    });
    welcomeBack(idsOf(items));
  }

  return {
    open,
    decided,
    leaveOut: (items) => void leave(items),
    takeBack: (items) => void bringBack(items),
    latest,
    forgetLatest,
  };
}
