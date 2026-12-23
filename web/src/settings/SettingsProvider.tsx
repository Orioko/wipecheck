import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import type { Message } from '../types.ts';
import { loadSettings, saveSettings, toMessage } from '../lib/backend.ts';
import { DEFAULT_SETTINGS, type Settings } from './settings.ts';

/** A function gets the latest settings, also when two changes come one right after the other. */
type Changes = Partial<Settings> | ((current: Settings) => Partial<Settings>);

interface SettingsStore {
  settings: Settings;
  saveError: Message | null;
  change: (changes: Changes) => void;
}

const SettingsContext = createContext<SettingsStore>({ settings: DEFAULT_SETTINGS, saveError: null, change: () => {} });

export const useSettings = () => useContext(SettingsContext);

export function SettingsProvider({ children }: { children: ReactNode }) {
  const latest = useRef(DEFAULT_SETTINGS);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [saveError, setSaveError] = useState<Message | null>(null);

  useEffect(() => {
    function use(loaded: Settings): void {
      latest.current = loaded;
      setSettings(loaded);
    }
    loadSettings().then(use, () => use(DEFAULT_SETTINGS));
  }, []);

  const change = useCallback((changes: Changes) => {
    const next = { ...latest.current, ...(typeof changes === 'function' ? changes(latest.current) : changes) };
    latest.current = next;
    setSettings(next);
    saveSettings(next).then(
      () => setSaveError(null),
      (error: unknown) => setSaveError(toMessage(error)),
    );
  }, []);

  const store = useMemo(() => settings && { settings, saveError, change }, [settings, saveError, change]);
  return store && <SettingsContext value={store}>{children}</SettingsContext>;
}
