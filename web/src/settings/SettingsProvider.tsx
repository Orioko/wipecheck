import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from 'react';
import type { Message } from '../types.ts';
import { loadSettings, saveSettings, toMessage } from '../lib/backend.ts';
import { DEFAULT_SETTINGS, type Settings } from './settings.ts';

interface SettingsStore {
  settings: Settings;
  saveError: Message | null;
  change: (changes: Partial<Settings>) => void;
}

const SettingsContext = createContext<SettingsStore>({ settings: DEFAULT_SETTINGS, saveError: null, change: () => {} });

export const useSettings = () => useContext(SettingsContext);

export function SettingsProvider({ children }: { children: ReactNode }) {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [saveError, setSaveError] = useState<Message | null>(null);

  useEffect(() => {
    loadSettings().then(setSettings, () => setSettings(DEFAULT_SETTINGS));
  }, []);

  const change = useCallback(
    (changes: Partial<Settings>) => {
      const next = { ...DEFAULT_SETTINGS, ...settings, ...changes };
      setSettings(next);
      saveSettings(next).then(
        () => setSaveError(null),
        (error: unknown) => setSaveError(toMessage(error)),
      );
    },
    [settings],
  );

  const store = useMemo(() => settings && { settings, saveError, change }, [settings, saveError, change]);
  return store && <SettingsContext value={store}>{children}</SettingsContext>;
}
