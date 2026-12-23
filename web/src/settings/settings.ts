import type { NotNeeded } from '../lib/notNeeded.ts';

export type ThemeChoice = 'system' | 'light' | 'dark';

/** `null` means that Wipecheck decides: the language of Windows, the drive with the most free space. */
export interface Settings {
  language: string | null;
  theme: ThemeChoice;
  skippedFolders: string[];
  hideNames: boolean;
  destination: string | null;
  notNeeded: NotNeeded;
}

export const DEFAULT_SETTINGS: Settings = {
  language: null,
  theme: 'system',
  skippedFolders: [],
  hideNames: false,
  destination: null,
  notNeeded: {},
};

/** What the user has decided about the findings has a button of its own in the report. */
export const toDefault = ({ notNeeded }: Settings): Settings => ({ ...DEFAULT_SETTINGS, notNeeded });

export const isDefault = (settings: Settings) => JSON.stringify(settings) === JSON.stringify(toDefault(settings));
