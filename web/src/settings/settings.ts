export type ThemeChoice = 'system' | 'light' | 'dark';

/** `null` means that Wipecheck decides: the language of Windows, the drive with the most free space. */
export interface Settings {
  language: string | null;
  theme: ThemeChoice;
  skippedFolders: string[];
  hideNames: boolean;
  destination: string | null;
}

export const DEFAULT_SETTINGS: Settings = {
  language: null,
  theme: 'system',
  skippedFolders: [],
  hideNames: false,
  destination: null,
};

export const isDefault = (settings: Settings) => JSON.stringify(settings) === JSON.stringify(DEFAULT_SETTINGS);
