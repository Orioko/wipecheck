import { useCallback, useState } from 'react';
import type { Scenario } from '../lib/places.ts';
import { isRecheckedByScan } from '../lib/tasks.ts';
import { useSettings } from '../settings/SettingsProvider.tsx';
import { useIdSet, type IdSet } from './useIdSet.ts';

/** What the user has decided. It outlives a change of the plan and a new scan. */
export interface Session {
  scenario: Scenario;
  setScenario: (scenario: Scenario) => void;
  doneTasks: IdSet;
  /** Only the ticks that the user has changed, so another plan brings its own defaults for the rest. */
  ticks: ReadonlyMap<string, boolean>;
  tick: (ids: string[], isTicked: boolean) => void;
  /** The place for the copy, unless the program should suggest one. */
  folder: string | null;
  setFolder: (folder: string) => void;
  areNamesHidden: boolean;
  setAreNamesHidden: (areHidden: boolean) => void;
  /** Opens the tasks again that a new scan checks by itself. */
  prepareForReport: () => void;
}

export function useSession(): Session {
  const [scenario, setScenario] = useState<Scenario>('reinstall');
  const [ticks, setTicks] = useState<ReadonlyMap<string, boolean>>(new Map());
  const [folder, setFolder] = useState<string | null>(null);
  const [hiding, setHiding] = useState<boolean | null>(null);
  const { settings } = useSettings();
  const doneTasks = useIdSet();

  const tick = useCallback((ids: string[], isTicked: boolean) => {
    setTicks((current) => new Map([...current, ...ids.map((id) => [id, isTicked] as const)]));
  }, []);

  function prepareForReport(): void {
    doneTasks.toggle([...doneTasks.ids].filter(isRecheckedByScan), false);
  }

  return {
    scenario,
    setScenario,
    doneTasks,
    ticks,
    tick,
    folder,
    setFolder,
    areNamesHidden: hiding ?? settings.hideNames,
    setAreNamesHidden: setHiding,
    prepareForReport,
  };
}
